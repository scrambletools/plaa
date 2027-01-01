# Sourced by ios/ffmpeg.sh and android/ffmpeg.sh: builds what FFmpeg and libass need, static, into $deps.
# Takes $prefix, $work, $deps, $cross (Meson's file), $jobs, $assembly, $cxx (the C++ library), ${cmake[@]}, ${configure[@]} and ${srt_options[@]}.

fetch() {
    [ -f "$prefix/$1" ] || curl -sSLf --retry 3 --retry-all-errors -o "$prefix/$1" "$3"
    echo "$2  $prefix/$1" | shasum -a 256 -c - >/dev/null || {
        echo "ffmpeg.sh: $1 is not the release" >&2
        rm -f "$prefix/$1"
        exit 1
    }
    mkdir -p "$work/$4"
    tar -xf "$prefix/$1" -C "$work/$4" --strip-components 1
}

github=https://github.com
fetch ffmpeg-9.1.tar.xz 1a4d394ae63d190a526cd052eb4415c156b5c5e2df37efab41a7de0b8fde2433 \
    https://ffmpeg.org/releases/ffmpeg-9.1.tar.xz ffmpeg
fetch dav1d-1.6.0.tar.bz2 5df52713ac44bb3465aa423ff6000974a783ff09d6b0bff4099488ea30bdc061 \
    https://code.videolan.org/videolan/dav1d/-/archive/1.6.0/dav1d-1.6.0.tar.bz2 dav1d
fetch srt-1.5.7.tar.gz 017cd1e437ef2073a4dd10ddf7b55e86bc3d6ebac0393d13bd22f6a57055d32b \
    $github/Haivision/srt/archive/refs/tags/v1.5.7.tar.gz srt
fetch libxml2-2.15.4.tar.gz bb01bd9ac9a7403f9706816fd6d3e7888041d32b0211075feb20e755d2a9f29d \
    $github/GNOME/libxml2/archive/refs/tags/v2.15.4.tar.gz libxml2
fetch freetype-2.15.0.tar.gz 87c7f1f8699b91e89f773f7dcfa505b044e1dae67f62a55d4e29c3afdcac4fb8 \
    $github/freetype/freetype/archive/refs/tags/VER-2-15-0.tar.gz freetype
fetch harfbuzz-15.2.0.tar.xz e2ec49090744383cdbe7df808c1cedaafba06a97be8dc4211fe546ba585f12cb \
    $github/harfbuzz/harfbuzz/releases/download/15.2.0/harfbuzz-15.2.0.tar.xz harfbuzz
fetch fribidi-1.0.18.tar.xz 1de5e8073d035388b71d0b2d452b1da1f8caeea8a7702997b401fe1b6250727f \
    $github/fribidi/fribidi/releases/download/v1.0.18/fribidi-1.0.18.tar.xz fribidi
fetch expat-2.11.0.tar.xz 61e7614b602201c28a189dafee78f5bceaee192bbde46a930752ff09cf5542fa \
    $github/libexpat/libexpat/releases/download/R_2_11_0/expat-2.11.0.tar.xz expat
fetch fontconfig-2.15.0.tar.xz 63a0658d0e06e0fa886106452b58ef04f21f58202ea02a94c39de0d3335d7c0e \
    https://www.freedesktop.org/software/fontconfig/release/fontconfig-2.15.0.tar.xz fontconfig
fetch libass-0.17.5.tar.xz 2dca25c0e0c837ddf00b52011b3f82cac1e4ddd3ad018227806b0c2288864acc \
    $github/libass/libass/releases/download/0.17.5/libass-0.17.5.tar.xz libass
fetch zimg-3.0.6.tar.gz be89390f13a5c9b2388ce0f44a5e89364a20c1c57ce46d382b1fcc3967057577 \
    $github/sekrit-twc/zimg/archive/refs/tags/release-3.0.6.tar.gz zimg
fetch opus-1.6.1.tar.gz bf0b97ec7a65890b8db90ef94c4d6c18de12584c3085031953a10986f5917745 \
    $github/xiph/opus/archive/refs/tags/v1.6.1.tar.gz opus
fetch lame-3.100.tar.gz ddfe36cab873794038ae2c1210557ad34857a4b6bdc515785d1da9e175b1da1e \
    https://downloads.sourceforge.net/project/lame/lame/3.100/lame-3.100.tar.gz lame
fetch svt-av1-4.2.0.tar.bz2 512f2ea5649e3e76c2dddcc25c2556fb67a9582baaab207c9c96161c94659dad \
    https://gitlab.com/AOMediaCodec/SVT-AV1/-/archive/v4.2.0/SVT-AV1-v4.2.0.tar.bz2 svt-av1

if declare -F patches >/dev/null; then patches; fi

export PKG_CONFIG_LIBDIR="$deps/lib/pkgconfig"

meson_build() {
    local name=$1
    shift
    (cd "$work/$name" && meson setup build --cross-file "$cross" --prefix "$deps" --libdir lib \
        --buildtype release --default-library static -Dprefer_static=true "$@" >"$work/$name.log" &&
        ninja -C build install >>"$work/$name.log") || { tail -n 60 "$work/$name.log" >&2; exit 1; }
}

cmake_build() {
    local name=$1
    shift
    (cmake -S "$work/$name" -B "$work/$name/out" -G Ninja -DCMAKE_BUILD_TYPE=Release \
        -DCMAKE_INSTALL_PREFIX="$deps" -DCMAKE_INSTALL_LIBDIR=lib -DBUILD_SHARED_LIBS=OFF \
        -DCMAKE_POSITION_INDEPENDENT_CODE=ON -DCMAKE_POLICY_VERSION_MINIMUM=3.5 \
        "${cmake[@]}" "$@" >"$work/$name.log" &&
        cmake --build "$work/$name/out" --parallel "$jobs" >>"$work/$name.log" &&
        cmake --install "$work/$name/out" >>"$work/$name.log") || { tail -n 60 "$work/$name.log" >&2; exit 1; }
}

meson_build dav1d -Denable_tools=false -Denable_tests=false "-Denable_asm=$assembly"
cmake_build libxml2 -DLIBXML2_WITH_PROGRAMS=OFF -DLIBXML2_WITH_TESTS=OFF -DLIBXML2_WITH_PYTHON=OFF \
    -DLIBXML2_WITH_ICONV=OFF -DLIBXML2_WITH_ZLIB=OFF
meson_build freetype -Dharfbuzz=disabled -Dpng=disabled -Dbrotli=disabled -Dbzip2=disabled -Dzlib=internal
meson_build harfbuzz -Dfreetype=enabled -Dglib=disabled -Dgobject=disabled -Dcairo=disabled -Dicu=disabled \
    -Dtests=disabled -Ddocs=disabled -Dutilities=disabled -Dintrospection=disabled -Dbenchmark=disabled
meson_build fribidi -Ddocs=false -Dbin=false -Dtests=false
cmake_build expat -DEXPAT_BUILD_TOOLS=OFF -DEXPAT_BUILD_EXAMPLES=OFF -DEXPAT_BUILD_TESTS=OFF -DEXPAT_BUILD_DOCS=OFF \
    -DEXPAT_SHARED_LIBS=OFF
meson_build fontconfig -Ddoc=disabled -Dnls=disabled -Dtests=disabled -Dtools=disabled \
    -Dcache-build=disabled
cmake_build srt -DENABLE_APPS=OFF -DENABLE_SHARED=OFF "${srt_options[@]}"
cmake_build opus -DOPUS_BUILD_PROGRAMS=OFF -DOPUS_BUILD_TESTING=OFF
cmake_build svt-av1 -DBUILD_APPS=OFF -DBUILD_TESTING=OFF \
    "-DCOMPILE_C_ONLY=$([ "$assembly" = true ] && echo OFF || echo ON)"

(cd "$work/lame" && ./configure --prefix="$deps" --disable-shared --enable-static --with-pic \
    --disable-frontend --disable-decoder --disable-gtktest "${configure[@]}" >"$work/lame.log" &&
    make -j"$jobs" install >>"$work/lame.log" 2>&1) || { tail -n 60 "$work/lame.log" >&2; exit 1; }
(cd "$work/zimg" && { ./autogen.sh && ./configure --prefix="$deps" --disable-shared --enable-static \
    --with-pic "${configure[@]}" && make -j"$jobs" install; } >"$work/zimg.log" 2>&1) ||
    { tail -n 60 "$work/zimg.log" >&2; exit 1; }

sed -i.bak "s/-lstdc++/-l$cxx/g" "$deps"/lib/pkgconfig/*.pc
sed -i.bak "s/^Libs.private:.*/Libs.private: -l$cxx -lm/" "$deps/lib/pkgconfig/zimg.pc"
rm "$deps"/lib/pkgconfig/*.bak

mkdir -p "$prefix/licenses"
cp "$work/dav1d/COPYING" "$prefix/licenses/dav1d.txt"
cp "$work/srt/LICENSE" "$prefix/licenses/srt.txt"
cp "$work/libxml2/Copyright" "$prefix/licenses/libxml2.txt"
cp "$work/freetype/docs/FTL.TXT" "$prefix/licenses/FreeType.txt"
cp "$work/harfbuzz/COPYING" "$prefix/licenses/HarfBuzz.txt"
cp "$work/fribidi/COPYING" "$prefix/licenses/FriBidi.txt"
cp "$work/expat/COPYING" "$prefix/licenses/expat.txt"
cp "$work/fontconfig/COPYING" "$prefix/licenses/fontconfig.txt"
cp "$work/libass/COPYING" "$prefix/licenses/libass.txt"
cp "$work/zimg/COPYING" "$prefix/licenses/zimg.txt"
cp "$work/opus/COPYING" "$prefix/licenses/opus.txt"
cp "$work/lame/COPYING" "$prefix/licenses/lame.txt"
cat "$work/svt-av1/LICENSE.md" "$work/svt-av1/PATENTS.md" >"$prefix/licenses/SVT-AV1.txt"
