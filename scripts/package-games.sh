#!/usr/bin/env bash
set -euo pipefail

platform=${1:?specify linux-x64, windows-x64 or macos-arm64}
suffix=
case "$platform" in
    windows-x64) suffix=.exe ;;
    linux-x64|macos-arm64) ;;
    *) exit 2 ;;
esac
export COPYFILE_DISABLE=1
out=$PWD/target/game-archives
mkdir -p "$out"
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
for manifest in games/*/Cargo.toml; do
    game=$(basename "$(dirname "$manifest")")
    name=$game-$platform
    dir=$stage/$name
    mkdir "$dir"
    cp "games/$game/README.md" "games/$game/CHANGELOG.md" "$dir/"
    cp "target/release/$game$suffix" "$dir/"
    if [[ $game != lantern ]]; then
        cp crates/vonk-window/NOTICES.md "$dir/"
        cp "${CARGO_HOME:-$HOME/.cargo}"/registry/src/*/sdl2-sys-0.39.0/SDL/LICENSE.txt "$dir/SDL-LICENSE.txt"
        if [[ $platform == macos-arm64 ]]; then
            lib=libSDL2-2.0.0.dylib
            src=$(otool -L "$dir/$game" | awk '/libSDL2-2.0.0.dylib / {print $1}')
            cp "$src" "$dir/$lib"
            chmod u+w "$dir/$lib"
            install_name_tool -id "@loader_path/$lib" "$dir/$lib"
            install_name_tool -change "$src" "@executable_path/$lib" "$dir/$game"
            codesign -fs - "$dir/$lib"
            codesign -fs - "$dir/$game"
            codesign -v "$dir/$lib" "$dir/$game"
        fi
    fi
    if [[ $platform == windows-x64 ]]; then
        (cd "$stage" && 7z a -tzip "$out/$name.zip" "$name")
    else
        tar -C "$stage" -czf "$out/$name.tar.gz" "$name"
    fi
done
