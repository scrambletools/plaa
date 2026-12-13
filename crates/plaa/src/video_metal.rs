//! On a Mac, a picture VideoToolbox decoded goes to the shader as Metal
//! textures of its own IOSurface's planes, which Core Video's texture
//! cache makes: nothing is copied to memory or uploaded. wgpu takes them
//! through its Metal backend, as textures of the formats the shader reads
//! the planes in. Where wgpu runs on no Metal device, or the cache will not
//! make them, the picture is uploaded as on any other system.

#![allow(unsafe_code)]

use std::ffi::c_void;
use std::ptr::{self, NonNull};
use std::sync::Arc;

use iced::wgpu;
use iced::wgpu::hal::api::Metal;
use metal::foreign_types::{ForeignType, ForeignTypeRef};
use scramble_media::frame::VideoFrame;

#[link(name = "CoreVideo", kind = "framework")]
unsafe extern "C" {
    fn CVMetalTextureCacheCreate(
        allocator: *const c_void,
        cache_attributes: *const c_void,
        metal_device: *mut c_void,
        texture_attributes: *const c_void,
        cache_out: *mut *mut c_void,
    ) -> i32;
    fn CVMetalTextureCacheCreateTextureFromImage(
        allocator: *const c_void,
        texture_cache: *mut c_void,
        source_image: *mut c_void,
        texture_attributes: *const c_void,
        pixel_format: usize,
        width: usize,
        height: usize,
        plane_index: usize,
        texture_out: *mut *mut c_void,
    ) -> i32;
    fn CVMetalTextureGetTexture(image: *mut c_void) -> *mut c_void;
    fn CVMetalTextureCacheFlush(texture_cache: *mut c_void, options: u64);
    fn CVPixelBufferGetWidthOfPlane(pixel_buffer: *mut c_void, plane_index: usize) -> usize;
    fn CVPixelBufferGetHeightOfPlane(pixel_buffer: *mut c_void, plane_index: usize) -> usize;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFRelease(object: *const c_void);
}

/// How many shown pictures' textures are kept, as the card may still be
/// reading them.
pub(crate) const KEPT: usize = 3;

/// Core Video's cache of Metal textures over pixel buffers, for one
/// device.
pub(crate) struct Cache(NonNull<c_void>);

// SAFETY: Core Video's texture cache may be used from any thread.
unsafe impl Send for Cache {}
// SAFETY: as above.
unsafe impl Sync for Cache {}

impl Cache {
    /// The cache for `device`, where wgpu runs it on Metal.
    pub(crate) fn new(device: &wgpu::Device) -> Option<Self> {
        // SAFETY: the Metal device wgpu runs on, read under its lock, and
        // Core Video's cache made on it, as Core Video documents.
        unsafe {
            let hal = device.as_hal::<Metal>()?;
            let metal_device = hal.raw_device().lock();
            let mut cache = ptr::null_mut();
            let status = CVMetalTextureCacheCreate(
                ptr::null(),
                ptr::null(),
                metal_device.as_ptr().cast(),
                ptr::null(),
                &mut cache,
            );
            let cache = NonNull::new(cache).filter(|_| status == 0).map(Self);
            if cache.is_none() {
                eprintln!("plaa: no Metal texture cache ({status}): pictures upload as elsewhere");
            }
            cache
        }
    }
}

impl Drop for Cache {
    fn drop(&mut self) {
        // SAFETY: the cache this holds the reference to.
        unsafe { CFRelease(self.0.as_ptr()) };
    }
}

/// A Core Video Metal texture, released as it goes.
struct CoreVideoTexture(NonNull<c_void>);

// SAFETY: only released, from whichever thread drops it.
unsafe impl Send for CoreVideoTexture {}
// SAFETY: as above.
unsafe impl Sync for CoreVideoTexture {}

impl Drop for CoreVideoTexture {
    fn drop(&mut self) {
        // SAFETY: the texture this holds the reference to.
        unsafe { CFRelease(self.0.as_ptr()) };
    }
}

/// What a shown picture keeps alive while the card may read its planes:
/// the picture, which holds its pixel buffer, and Core Video's textures
/// over it.
pub(crate) struct Kept {
    _frame: Arc<VideoFrame>,
    _textures: Vec<CoreVideoTexture>,
}

/// A plane's texture, its size and its format.
pub(crate) type Plane = (wgpu::Texture, (u32, u32), wgpu::TextureFormat);

/// `frame`'s planes as textures of `formats`, straight from the decoder's
/// pixel buffer, and what keeps them: none where the picture has no such
/// buffer, or a plane will not be made.
pub(crate) fn import(
    device: &wgpu::Device,
    cache: &Cache,
    frame: &Arc<VideoFrame>,
    formats: &[wgpu::TextureFormat],
) -> Option<(Vec<Plane>, Kept)> {
    let image = frame.surface()?;
    let mut planes = Vec::with_capacity(formats.len());
    let mut kept = Vec::with_capacity(formats.len());
    for (plane, format) in formats.iter().enumerate() {
        // Each plane read as the shader reads it: a byte a channel, the
        // same bytes a texel as the pixel buffer's.
        let pixel = match format {
            wgpu::TextureFormat::R8Unorm => metal::MTLPixelFormat::R8Unorm,
            wgpu::TextureFormat::Rg8Unorm => metal::MTLPixelFormat::RG8Unorm,
            wgpu::TextureFormat::Rgba8Unorm => metal::MTLPixelFormat::RGBA8Unorm,
            _ => return None,
        };
        // SAFETY: the pixel buffer is alive while `frame` is; Core Video
        // makes a texture over its plane, which wgpu takes as a texture of
        // its Metal device, of the size and format it was made with.
        unsafe {
            let width = CVPixelBufferGetWidthOfPlane(image.as_ptr(), plane);
            let height = CVPixelBufferGetHeightOfPlane(image.as_ptr(), plane);
            let mut made = ptr::null_mut();
            let status = CVMetalTextureCacheCreateTextureFromImage(
                ptr::null(),
                cache.0.as_ptr(),
                image.as_ptr(),
                ptr::null(),
                pixel as usize,
                width,
                height,
                plane,
                &mut made,
            );
            let made = CoreVideoTexture(NonNull::new(made).filter(|_| status == 0)?);
            let raw = NonNull::new(CVMetalTextureGetTexture(made.0.as_ptr()))?;
            let texture = metal::TextureRef::from_ptr(raw.as_ptr().cast()).to_owned();
            let size = (u32::try_from(width).ok()?, u32::try_from(height).ok()?);
            let hal = wgpu::hal::metal::Device::texture_from_raw(
                texture,
                *format,
                metal::MTLTextureType::D2,
                1,
                1,
                wgpu::hal::CopyExtent {
                    width: size.0,
                    height: size.1,
                    depth: 1,
                },
            );
            let texture = device.create_texture_from_hal::<Metal>(
                hal,
                &wgpu::TextureDescriptor {
                    label: Some("plaa video plane, the decoder's"),
                    size: wgpu::Extent3d {
                        width: size.0,
                        height: size.1,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: *format,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                },
            );
            planes.push((texture, size, *format));
            kept.push(made);
        }
    }
    // SAFETY: lets the cache recycle what no texture holds any more.
    unsafe { CVMetalTextureCacheFlush(cache.0.as_ptr(), 0) };
    Some((
        planes,
        Kept {
            _frame: frame.clone(),
            _textures: kept,
        },
    ))
}
