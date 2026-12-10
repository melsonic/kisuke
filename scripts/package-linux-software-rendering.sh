#!/usr/bin/env bash
set -euo pipefail

binary=$1
archive=$2
stage=$(mktemp -d)
trap 'rm -rf -- "$stage"' EXIT

package=$(basename "$archive" .tar.xz)
bundle="$stage/$package"
mkdir -p "$bundle/loader" "$bundle/driver" "$bundle/licenses"

copy_library() {
    local library=$1 destination=$2
    local soname=${library##*/} owner
    cp -L "$library" "$destination/$soname"
    # ldd and dpkg can disagree on whether a library path starts with /usr.
    if ! owner=$(dpkg-query -S "$library" 2>/dev/null); then
        case "$library" in
            /lib/*) owner=$(dpkg-query -S "/usr$library") ;;
            /usr/lib/*) owner=$(dpkg-query -S "${library#/usr}") ;;
            *) echo "No system package owns $library" >&2; return 1 ;;
        esac
    fi
    owner=${owner%%: *}
    owner=${owner%%:*}
    cp "/usr/share/doc/$owner/copyright" "$bundle/licenses/$owner.txt"
}

install -m 755 "$binary" "$bundle/devlab"
cp LICENSE "$bundle/licenses/Kisuke.txt"

# Use the Ubuntu 22.04 runtime from the release build runner.
libraries=/usr/lib/x86_64-linux-gnu
lavapipe="$libraries/libvulkan_lvp.so"
copy_library "$libraries/libvulkan.so.1" "$bundle/loader"
copy_library "$lavapipe" "$bundle/driver"

dependencies=$(ldd "$lavapipe")
if [[ $dependencies == *'not found'* ]]; then
    echo "$dependencies" >&2
    exit 1
fi
while read -r library; do
    case ${library##*/} in
        # Use the host's C library and compiler runtime.
        libc.so.*|libdl.so.*|libm.so.*|libpthread.so.*|librt.so.*|libstdc++.so.*|libgcc_s.so.*) continue ;;
    esac
    copy_library "$library" "$bundle/driver"
done < <(awk '$2 == "=>" && $3 ~ /^\// { print $3 }' <<< "$dependencies")

# Keep Mesa's private dependencies off the app's global library search path.
for library in "$bundle/driver/"*.so*; do
    patchelf --set-rpath '$ORIGIN' "$library"
done
jq '.ICD.library_path = "./libvulkan_lvp.so"' \
    /usr/share/vulkan/icd.d/lvp_icd.x86_64.json > "$bundle/driver/lavapipe.json"

cat > "$bundle/kisuke" <<'LAUNCHER'
#!/bin/sh
set -eu

bundle=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P)
export LD_LIBRARY_PATH="$bundle/loader${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export VK_ICD_FILENAMES="$bundle/driver/lavapipe.json"
export VK_DRIVER_FILES="$VK_ICD_FILENAMES"
exec "$bundle/devlab" "$@"
LAUNCHER
chmod 755 "$bundle/kisuke"

tar -C "$stage" -cJf "$archive" "$package"
