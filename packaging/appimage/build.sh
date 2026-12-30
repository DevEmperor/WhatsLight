#!/usr/bin/env bash
# Builds WhatsLight as one file that runs on nearly every Linux: WhatsLight-<version>-x86_64.AppImage
#
#     packaging/appimage/build.sh [folder for the result]
#     TEST=1 packaging/appimage/build.sh    only the folder AppDir-test, with a WhatsLight that the click tests can use:
#                                           APP=~/.cache/whatslight-build/AppDir-test/AppRun tools/click.sh
#     TEST=both packaging/appimage/build.sh   that folder and the file. Hardly slower, because only the start of the program
#                                             differs and all the rest is built once
#
# The system that builds it does not matter: compiler, Qt and an old C library (2.28) come from conda-forge into a folder
# of their own, ~/.cache/whatslight-build (about 8 GB while it builds, 4 after tools/tidy.sh all, WHATSLIGHT_BUILD names
# another one). Only curl, git, python3 and libclang have to be there. Delete that folder to start from scratch, or its
# folder "own" to build only FFmpeg and the parts of KDE again.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
[[ -n ${GENTLE:-} ]] || exec "$root/tools/gently.sh" "$here/build.sh" "$@"
out=$(mkdir -p "${1:-$root/packaging/out}" && cd "${1:-$root/packaging/out}" && pwd)
cache=${WHATSLIGHT_BUILD:-$HOME/.cache/whatslight-build}
version=$(cat "$root/VERSION")
case ${TEST:-} in
"") kinds=(program) ;;
both) kinds=(test program) ;;
*) kinds=(test) ;;
esac
jobs=${JOBS:-6}

FFMPEG=9.1
FFMPEG_SHA=1a4d394ae63d190a526cd052eb4415c156b5c5e2df37efab41a7de0b8fde2433
KDE=6.30.0
ECM_SHA=22c9f7ff930dae7329faebf2942d2424f4a298c43bb3f11e217be6b12f227f6e
# In this order, some need others
KDE_PARTS=(
    kconfig:0e98bac324cd716849202d4b246a948e363d6792a8eb09c78417cdde9559f56e
    kcoreaddons:cc68fe15beb0fca2036cff8742f468c1345406bf99793fffacbf8f2a3f89bc4b
    kwindowsystem:639a501b877446b19905399d27e2be2b6ebb0bb481abe3209dc4d535a12e12ca
    kdbusaddons:063ef80460f76d86dc4b033ef04b65b69ba82ee0de410440fe609465e7f5a997
    kglobalaccel:e532ebd4cbfc8d6d79c6c38c556f1871315fedae8db2b69b574b9c496f171473
    knotifications:09ad50570b26aada0408bb9ccfaabf629c56ec89a9972c8b0e155ab780f577cf
    kstatusnotifieritem:373fb23fe6a5c0c5c755c473e7cf272796ea59891c05157c3a7e9607a4c4af4f
)
RUST=1.100.1
RUSTUP=1.29.4
RUSTUP_SHA=dd881cd289f588cae10e098b675fe77e2dc66cba7246a2ef2381f33a0f363c13
RUNTIME_SHA=617aa77314d57c8b8e4fae9c3f0b35af7b30d5529cb69e98f64f92510ed98a46

mkdir -p "$cache/bin" "$cache/src"
cd "$cache"

fetch() { # address, file, sha256
    [ -f "$2" ] || { curl -fL --retry 3 -o "$2.part" "$1" && mv -f "$2.part" "$2"; }
    [ -z "$3" ] || echo "$3  $2" | sha256sum -c --quiet
}
# Runs a function and only shows what it says if it fails
quietly() { # name, function
    local status=0
    # Not after "||", where a function goes on after an error
    set +e
    (set -e; "$2") >"$1.log" 2>&1
    status=$?
    set -e
    [ $status -eq 0 ] || { grep -n "error" "$1.log" | head -20 || true; tail -n 30 "$1.log"; exit 1; }
}

# --- compiler and libraries -------------------------------------------------------------------------------------------
export MAMBA_ROOT_PREFIX=$cache/mamba
env=$cache/mamba/envs/build
if [ ! -x "$env/bin/pdftoppm" ] || [ ! -d licences ]; then
    rm -rf "$env" licences
    fetch https://github.com/mamba-org/micromamba-releases/releases/latest/download/micromamba-linux-64 bin/micromamba ""
    chmod +x bin/micromamba
    # Exactly these, so that every build has the same libraries
    bin/micromamba create -y -q -n build --no-deps --file "$here/packages.txt"
    # Of the packages themselves only the licences are needed again, collect.py puts them into the AppImage
    find mamba/pkgs -type d -path "*/info/licenses" | while read -r texts; do
        package=${texts%/info/licenses}
        mkdir -p "licences/${package##*/}"
        cp -r "$texts/." "licences/${package##*/}/"
    done
    [ -d licences ] || { echo "No licences in the packages" >&2; exit 1; }
    rm -rf mamba/pkgs
fi
sysroot=$env/x86_64-conda-linux-gnu/sysroot
clang=${LIBCLANG_PATH:-$(dirname "$(ls /usr/lib/libclang.so /usr/lib64/libclang.so /usr/lib/llvm*/lib/libclang.so 2>/dev/null | tail -1)")}
export PATH=$env/bin:/usr/bin:/bin CONDA_PREFIX=$env CONDA_BUILD_SYSROOT=$sysroot
export PKG_CONFIG_LIBDIR=$cache/own/lib/pkgconfig:$env/lib/pkgconfig:$env/share/pkgconfig PKG_CONFIG_PATH=
export CC=$env/bin/x86_64-conda-linux-gnu-gcc CXX=$env/bin/x86_64-conda-linux-gnu-g++
unset CFLAGS CXXFLAGS LDFLAGS LD_LIBRARY_PATH QT_PLUGIN_PATH RUSTFLAGS
link="-Wl,--as-needed,-rpath-link,$env/lib,-rpath-link,$cache/own/lib"

# --- FFmpeg: everything it can read by itself, and only what WhatsLight writes ------------------------------------------
ffmpeg_parts() {
    rm -rf ffmpeg && mkdir ffmpeg
    tar xf "src/ffmpeg-$FFMPEG.tar.xz" -C src
    cd ffmpeg
    "../src/ffmpeg-$FFMPEG/configure" --prefix="$cache/own" --cc="$CC" --cxx="$CXX" --ld="$CC" \
        --extra-cflags="-I$env/include" --extra-ldflags="-L$env/lib -Wl,-rpath-link,$env/lib" --pkg-config=pkg-config \
        --enable-shared --disable-static --disable-doc --disable-debug --disable-autodetect --disable-network \
        --disable-ffplay --disable-avdevice --enable-gpl --enable-version3 \
        --enable-libx264 --enable-libopus --enable-libdav1d --enable-libwebp --enable-zlib --enable-vaapi --enable-libdrm \
        --disable-encoders --enable-encoder=libx264,aac,libopus,mjpeg,png,rawvideo,libwebp,libwebp_anim,pcm_s16le,pcm_f32le \
        --disable-muxers --enable-muxer=mp4,mov,ipod,ogg,opus,wav,image2,image2pipe,webp,rawvideo,pcm_s16le,pcm_f32le,null,framehash,framemd5
    make -j"$jobs"
    make install
}
if [ ! -x own/bin/ffprobe ]; then
    fetch "https://ffmpeg.org/releases/ffmpeg-$FFMPEG.tar.xz" "src/ffmpeg-$FFMPEG.tar.xz" "$FFMPEG_SHA"
    quietly ffmpeg ffmpeg_parts
fi

# --- the parts of KDE that talk to the desktop: tray, notifications, keys, windows ----------------------------------------
kde_part() {
    rm -rf "src/$part-$KDE" "kde/$part"
    tar xf "src/$part-$KDE.tar.xz" -C src
    # These two are only there for kinds of file systems and for sounds, which WhatsLight plays itself
    sed -i "s/find_package(LibMount REQUIRED)/set(LibMount_FOUND FALSE)/; s/find_package(Canberra REQUIRED)//" "src/$part-$KDE/CMakeLists.txt"
    # Nothing of the system that builds it. Without the parts for QML and Python, Qt activates windows on Wayland by itself.
    cmake -G Ninja -S "src/$part-$KDE" -B "kde/$part" -DCMAKE_BUILD_TYPE=Release -DBUILD_TESTING=OFF -DCMAKE_PREFIX_PATH="$cache/own;$env" \
        -DCMAKE_IGNORE_PREFIX_PATH="/;/usr;/usr/local" -DCMAKE_DISABLE_FIND_PACKAGE_UDev=ON -DCMAKE_INSTALL_PREFIX="$cache/own" -DKDE_INSTALL_LIBDIR=lib -DKDE_INSTALL_QMLDIR=lib/qt6/qml -DKDE_INSTALL_QTPLUGINDIR=lib/qt6/plugins \
        -DCMAKE_EXE_LINKER_FLAGS="$link" -DCMAKE_SHARED_LINKER_FLAGS="$link" -DCMAKE_MODULE_LINKER_FLAGS="$link" \
        -DBUILD_PYTHON_BINDINGS=OFF -DBUILD_HTML_DOCS=OFF -DBUILD_MAN_DOCS=OFF -DBUILD_QCH=OFF -DKF_SKIP_PO_PROCESSING=ON -DQT_NO_PRIVATE_MODULE_WARNING=ON \
        -DUSE_DBUS=ON -DKCONFIG_USE_QML=OFF -DKCOREADDONS_USE_QML=OFF -DKWINDOWSYSTEM_QML=OFF -DKWINDOWSYSTEM_WAYLAND=OFF \
        -DBUILD_DESIGNERPLUGIN=OFF
    cmake --build "kde/$part" -j "$jobs"
    cmake --install "kde/$part"
}
if [ ! -f own/lib/cmake/ECM/ECMConfig.cmake ] && [ ! -f own/share/ECM/cmake/ECMConfig.cmake ]; then
    fetch "https://download.kde.org/stable/frameworks/${KDE%.*}/extra-cmake-modules-$KDE.tar.xz" "src/extra-cmake-modules-$KDE.tar.xz" "$ECM_SHA"
    part=extra-cmake-modules
    quietly kde-$part kde_part
fi
for one in "${KDE_PARTS[@]}"; do
    part=${one%:*}
    [ -f "own/$part.done" ] && continue
    fetch "https://download.kde.org/stable/frameworks/${KDE%.*}/$part-$KDE.tar.xz" "src/$part-$KDE.tar.xz" "${one#*:}"
    quietly "kde-$part" kde_part
    touch "own/$part.done"
done

# --- the program --------------------------------------------------------------------------------------------------------
# A Rust of its own as well, that of the system may want a newer C library
export RUSTUP_HOME=$cache/rust RUSTUP_TOOLCHAIN=$RUST
if [ ! -d "$cache/rust/toolchains/$RUST-x86_64-unknown-linux-gnu" ]; then
    mkdir -p rust
    fetch "https://static.rust-lang.org/rustup/archive/$RUSTUP/x86_64-unknown-linux-gnu/rustup-init" bin/rustup-init "$RUSTUP_SHA"
    chmod +x bin/rustup-init
    env -u RUSTUP_TOOLCHAIN CARGO_HOME="$cache/rust/cargo" bin/rustup-init -y -q --no-modify-path --profile minimal --default-toolchain "$RUST"
fi
export PATH=$cache/rust/toolchains/$RUST-x86_64-unknown-linux-gnu/bin:$PATH
export CARGO_HOME=${CARGO_HOME:-$HOME/.cargo} CARGO_BUILD_JOBS=$jobs
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=$CC CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_AR=$env/bin/x86_64-conda-linux-gnu-ar
# Messages about faults name source files, those need no home folder in front
export RUSTFLAGS="--remap-path-prefix=$cache=build --remap-path-prefix=$root=whatslight --remap-path-prefix=$HOME=~ -Clink-arg=$link"
export CFLAGS="-O2 -ffile-prefix-map=$cache=build -ffile-prefix-map=$HOME=~" CXXFLAGS="-O2 -ffile-prefix-map=$cache=build -ffile-prefix-map=$HOME=~"
export LIBCLANG_PATH=$clang BINDGEN_EXTRA_CLANG_ARGS="--sysroot=$sysroot -I$("$CC" -print-file-name=include)"
export VULKAN_SDK=$env CMAKE_PREFIX_PATH="$cache/own:$env" CMAKE_BUILD_PARALLEL_LEVEL=$jobs
program() {
    local scripts=OFF
    [[ $kind == program ]] || scripts=ON
    "$CC" -O2 -Wall -Wextra -c -o compat.o "$here/compat.c"
    cmake -G Ninja -S "$root" -B program -DWHATSLIGHT_DEVELOPMENT=$scripts -DCMAKE_BUILD_TYPE=Release -DCMAKE_PREFIX_PATH="$cache/own;$env" -DCMAKE_INSTALL_PREFIX=/usr \
        -DCMAKE_EXE_LINKER_FLAGS="$link $cache/compat.o" -DCMAKE_SHARED_LINKER_FLAGS="$link" -DCMAKE_SKIP_INSTALL_RPATH=ON -DWHATSLIGHT_CARGO_DIR="$cache/target"
    cmake --build program -j "$jobs"
    rm -rf installed
    DESTDIR=$cache/installed cmake --install program
}

# --- one file ------------------------------------------------------------------------------------------------------------
folder() {
    app=$cache/AppDir
    [[ $kind == program ]] || app+=-test
    "$here/collect.py" "$env" "$cache" "$app"
    "$CC" -O2 -Wall -Wextra -s -o "$app/AppRun" "$here/launcher.c" -ldl
    # The compiler notes its own folder in it. Removing alone would leave the text in the file
    "$env/bin/patchelf" --set-rpath / "$app/AppRun"
    "$env/bin/patchelf" --remove-rpath "$app/AppRun"
    cp "$root/icons/app/whatslight.svg" "$app/net.devemperor.whatslight.svg"
    ln -s net.devemperor.whatslight.svg "$app/.DirIcon"
    # Menus see this one only if another program puts the AppImage into them. WhatsLight itself does it better
    sed "s/^Exec=.*/&\nX-AppImage-Version=$version/;/^\[Desktop Action/,\$!b" "$root/packaging/net.devemperor.whatslight.desktop" >"$app/net.devemperor.whatslight.desktop"
    licenses=$app/usr/share/licenses
    cp "$root/LICENSE" "$licenses/WhatsLight.txt"
    cp "$root/THIRD-PARTY.md" "$root/icons/LICENSE-MATERIAL-ICONS" "$licenses/"
    (cd "$root" && tools/licenses.py) >"$licenses/rust-libraries.txt"
    if grep -rlF -e "$HOME/" "$app"; then
        echo "These files say where they were built" >&2
        exit 1
    fi
    echo "$app"
}
for kind in "${kinds[@]}"; do
    quietly "$kind" program
    folder
done

[[ $kind == program ]] || exit 0
fetch https://github.com/AppImage/type2-runtime/releases/download/continuous/runtime-x86_64 runtime-x86_64 "$RUNTIME_SHA"
rm -f app.squashfs
mksquashfs "$app" app.squashfs -root-owned -noappend -quiet -no-progress -comp zstd -Xcompression-level 19 -b 256K -mkfs-time 0 >/dev/null
result=$out/WhatsLight-$version-x86_64.AppImage
cat runtime-x86_64 app.squashfs >"$result.part"
chmod 755 "$result.part"
mv -f "$result.part" "$result"
echo "$result  $(du -h "$result" | cut -f1)"
