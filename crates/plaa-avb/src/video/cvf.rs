//! IEEE 1722-2016's Compressed Video Format: the frames a video talker
//! sends (8), H.264 (8.5) and MJPEG (8.4) by their RTP payload formats,
//! and the stream formats that say which (Annex I; IEEE 1722.1-2021,
//! 7.3.3), which `atdecc` leaves undecoded.

use atdecc::stream_format::StreamFormat;

/// The AVTP subtype of compressed video.
pub const SUBTYPE: u8 = 0x03;

/// The format field of an RFC payload type, the only one 1722-2016 gives.
const FORMAT_RFC: u8 = 0x02;

/// Format subtypes (8.4.2).
const MJPEG: u8 = 0x00;
const H264: u8 = 0x01;

/// Octets of the stream header, through `packet_info`.
const HEADER: usize = 24;

/// Octets of H.264's `h264_timestamp`, at the payload's start.
const H264_HEADER: usize = 4;

/// The Ethernet type of AVTP, and of a VLAN tag.
const ETHERTYPE_AVTP: u16 = 0x22f0;
const ETHERTYPE_VLAN: u16 = 0x8100;

/// How a video stream is coded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Codec {
    /// H.264, RFC 6184.
    H264,
    /// Motion JPEG, RFC 2435.
    Mjpeg,
}

impl Codec {
    fn subtype(self) -> u8 {
        match self {
            Codec::H264 => H264,
            Codec::Mjpeg => MJPEG,
        }
    }

    fn of(subtype: u8) -> Option<Self> {
        match subtype {
            H264 => Some(Codec::H264),
            MJPEG => Some(Codec::Mjpeg),
            _ => None,
        }
    }
}

/// What a video stream format says: its codec, and for MJPEG, which
/// carries them, its picture's size and scan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VideoFormat {
    pub codec: Codec,
    /// Width and height in pixels, as MJPEG's format gives them in
    /// blocks of eight. H.264's say none: its pictures carry their size.
    pub size: Option<(u32, u32)>,
    /// MJPEG's pictures are whole frames, not fields.
    pub progressive: bool,
}

/// The video a stream format describes, where it is compressed video of
/// an RFC payload format plaa decodes. Octets from the first: v and
/// subtype, format, format subtype, then H.264's reserved, or MJPEG's p
/// in the top bit, a reserved octet, RFC 2435's type, and the width and
/// height in blocks of eight.
pub fn video_format(format: StreamFormat) -> Option<VideoFormat> {
    let [first, kind, subtype, flags, _, _, width, height] = format.0.to_be_bytes();
    if first != SUBTYPE || kind != FORMAT_RFC {
        return None;
    }
    let codec = Codec::of(subtype)?;
    Some(match codec {
        Codec::H264 => VideoFormat {
            codec,
            size: None,
            progressive: true,
        },
        Codec::Mjpeg => VideoFormat {
            codec,
            size: (width > 0 && height > 0).then(|| (u32::from(width) * 8, u32::from(height) * 8)),
            progressive: flags & 0x80 != 0,
        },
    })
}

/// The stream format of H.264 video.
pub fn h264_format() -> StreamFormat {
    StreamFormat(u64::from_be_bytes([
        SUBTYPE, FORMAT_RFC, H264, 0, 0, 0, 0, 0,
    ]))
}

/// The stream format of progressive MJPEG of RFC 2435's `kind` (0 for
/// 4:2:2, 1 for 4:2:0) at `width` by `height` pixels, each a multiple
/// of eight up to 2040.
pub fn mjpeg_format(kind: u8, width: u32, height: u32) -> StreamFormat {
    let blocks = |pixels: u32| u8::try_from(pixels / 8).unwrap_or(u8::MAX);
    StreamFormat(u64::from_be_bytes([
        SUBTYPE,
        FORMAT_RFC,
        MJPEG,
        0x80,
        0,
        kind,
        blocks(width),
        blocks(height),
    ]))
}

/// A compressed video frame's header and payload, as read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pdu<'a> {
    pub stream_id: u64,
    pub sequence: u8,
    /// `avtp_timestamp`, where `tv` says it is valid: the low 32 bits of
    /// gPTP time in nanoseconds at which the picture is due.
    pub timestamp: Option<u32>,
    /// H.264's `h264_timestamp`, where `ptv` says it is valid: when the
    /// picture shows, as `timestamp` is when it is decoded.
    pub h264_timestamp: Option<u32>,
    pub codec: Codec,
    /// The `M` bit: the last frame of a picture.
    pub marker: bool,
    /// The RFC payload, after H.264's timestamp.
    pub payload: &'a [u8],
}

/// The AVTP data unit of an Ethernet frame, after its header and any
/// VLAN tag, where it is AVTP.
pub fn avtpdu(frame: &[u8]) -> Option<&[u8]> {
    let ethertype = |at: usize| Some(u16::from_be_bytes(frame.get(at..at + 2)?.try_into().ok()?));
    match ethertype(12)? {
        ETHERTYPE_AVTP => frame.get(14..),
        ETHERTYPE_VLAN if ethertype(16)? == ETHERTYPE_AVTP => frame.get(18..),
        _ => None,
    }
}

/// Reads a compressed video data unit: version 0, a stream ID, an RFC
/// payload format plaa decodes, and as long as it says.
pub fn parse(avtpdu: &[u8]) -> Option<Pdu<'_>> {
    if avtpdu.len() < HEADER || avtpdu[0] != SUBTYPE {
        return None;
    }
    let flags = avtpdu[1];
    // sv set, version 0.
    if flags & 0x80 == 0 || flags & 0x70 != 0 {
        return None;
    }
    if avtpdu[16] != FORMAT_RFC {
        return None;
    }
    let codec = Codec::of(avtpdu[17])?;
    let length = usize::from(u16::from_be_bytes([avtpdu[20], avtpdu[21]]));
    let data = avtpdu.get(HEADER..HEADER + length)?;
    let info = avtpdu[22];
    let word = |at: usize| u32::from_be_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]]);
    let (h264_timestamp, payload) = match codec {
        Codec::H264 => {
            if data.len() < H264_HEADER {
                return None;
            }
            ((info & 0x20 != 0).then(|| word(0)), &data[H264_HEADER..])
        }
        Codec::Mjpeg => (None, data),
    };
    Some(Pdu {
        stream_id: u64::from_be_bytes(avtpdu[4..12].try_into().ok()?),
        sequence: avtpdu[2],
        timestamp: (flags & 0x01 != 0)
            .then(|| u32::from_be_bytes(avtpdu[12..16].try_into().unwrap_or_default())),
        h264_timestamp,
        codec,
        marker: info & 0x10 != 0,
        payload,
    })
}

/// Writes a compressed video data unit to `out`: what a talker sends,
/// and what plaa's tests read back.
pub fn build(out: &mut Vec<u8>, pdu: &Pdu<'_>) {
    out.clear();
    let h264 = pdu.codec == Codec::H264;
    let length = pdu.payload.len() + if h264 { H264_HEADER } else { 0 };
    out.push(SUBTYPE);
    out.push(0x80 | u8::from(pdu.timestamp.is_some()));
    out.push(pdu.sequence);
    out.push(0);
    out.extend_from_slice(&pdu.stream_id.to_be_bytes());
    out.extend_from_slice(&pdu.timestamp.unwrap_or(0).to_be_bytes());
    out.push(FORMAT_RFC);
    out.push(pdu.codec.subtype());
    out.extend_from_slice(&[0, 0]);
    out.extend_from_slice(&u16::try_from(length).unwrap_or(u16::MAX).to_be_bytes());
    let ptv = if pdu.h264_timestamp.is_some() {
        0x20
    } else {
        0
    };
    out.push(ptv | if pdu.marker { 0x10 } else { 0 });
    out.push(0);
    if h264 {
        out.extend_from_slice(&pdu.h264_timestamp.unwrap_or(0).to_be_bytes());
    }
    out.extend_from_slice(pdu.payload);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// esp-cam's two formats, as esp-devices encodes them.
    #[test]
    fn esp_cams_formats_are_read() {
        let h264 = StreamFormat(0x0302_0100_0000_0000);
        assert_eq!(h264, h264_format());
        assert_eq!(
            video_format(h264),
            Some(VideoFormat {
                codec: Codec::H264,
                size: None,
                progressive: true
            })
        );
        let mjpeg = StreamFormat(0x0302_0080_0001_f087);
        assert_eq!(mjpeg, mjpeg_format(1, 1920, 1080));
        assert_eq!(
            video_format(mjpeg),
            Some(VideoFormat {
                codec: Codec::Mjpeg,
                size: Some((1920, 1080)),
                progressive: true
            })
        );
        // Audio, and JPEG 2000, are not video plaa decodes.
        assert_eq!(video_format(StreamFormat(0x0205_0220_0080_6000)), None);
        assert_eq!(video_format(StreamFormat(0x0302_0280_0000_0000)), None);
        assert_eq!(video_format(StreamFormat(0x8302_0100_0000_0000)), None);
    }

    #[test]
    fn a_unit_reads_back_as_written() {
        let payload = [0x65, 1, 2, 3];
        let pdu = Pdu {
            stream_id: 0x8c1f_6436_c180_0000,
            sequence: 9,
            timestamp: Some(0x1234_5678),
            h264_timestamp: Some(0x1234_9999),
            codec: Codec::H264,
            marker: true,
            payload: &payload,
        };
        let mut out = Vec::new();
        build(&mut out, &pdu);
        assert_eq!(out.len(), 24 + 4 + payload.len());
        assert_eq!(out[22], 0x30);
        assert_eq!(parse(&out), Some(pdu.clone()));
        // In a frame, tagged or not.
        let mut frame = vec![0u8; 12];
        frame.extend_from_slice(&[0x81, 0x00, 0x40, 0x02, 0x22, 0xf0]);
        frame.extend_from_slice(&out);
        assert_eq!(avtpdu(&frame).and_then(parse), Some(pdu.clone()));
        // A JPEG unit has no H.264 timestamp, and here no marker.
        let jpeg = Pdu {
            codec: Codec::Mjpeg,
            h264_timestamp: None,
            marker: false,
            timestamp: None,
            ..pdu
        };
        build(&mut out, &jpeg);
        assert_eq!(out.len(), 24 + payload.len());
        assert_eq!(parse(&out), Some(jpeg));
        // Shorter than it says.
        out.pop();
        assert_eq!(parse(&out), None);
    }
}
