#!/bin/sh
set -eu

fail() {
    printf '%s\n' "$*" >&2
    exit 1
}

repository=${1:-}
case "$repository" in
    *[!A-Za-z0-9_./-]*) fail 'Usage: sh install.sh OWNER/REPO' ;;
esac
if [ "$#" -ne 1 ] ||
    ! printf '%s\n' "$repository" | LC_ALL=C grep -Eq '^[A-Za-z0-9][A-Za-z0-9-]*/[A-Za-z0-9_.-]+$' ||
    [ "$repository" = "${repository%%/*}/." ] ||
    [ "$repository" = "${repository%%/*}/.." ]; then
    fail 'Usage: sh install.sh OWNER/REPO'
fi

platform=$(uname -s):$(uname -m)
case "$platform" in
    Linux:x86_64) asset=devlab-linux-x86_64 ;;
    Darwin:arm64) asset=devlab-macos-arm64 ;;
    Darwin:x86_64) asset=devlab-macos-x86_64 ;;
    *) fail "No Kisuke release binary for $platform" ;;
esac

github() {
    curl -q --fail --silent --show-error --location --max-redirs 8 \
        --proto '=https' --proto-redir '=https' --connect-timeout 10 "$@"
}

releases="https://github.com/$repository/releases"
latest=$(github --max-time 30 --output /dev/null --write-out '%{url_effective}' "$releases/latest")
tag=${latest##*/}
if ! printf '%s\n' "$latest" | LC_ALL=C grep -Eq '^https://github\.com/[^/]+/[^/]+/releases/tag/v[0-9]+\.[0-9]+\.[0-9]+$'; then
    fail "Could not resolve a stable Kisuke release for $repository"
fi

directory=${DEVLAB_INSTALL_DIR:-${HOME:?HOME is required}/.local/bin}
case "$directory" in
    /*) ;;
    *) directory=$PWD/$directory ;;
esac
destination=$directory/devlab
[ ! -d "$destination" ] || fail "The install path is a directory: $destination"
mkdir -p "$directory"
stage=$(mktemp -d "$directory/.devlab-install.XXXXXX")
trap 'rm -rf "$stage"' 0
trap 'exit 1' HUP INT TERM

github --max-time 30 --output "$stage/SHA256SUMS" "$releases/download/$tag/SHA256SUMS"
expected=$(awk -v asset="$asset" '$2 == asset { print $1 }' "$stage/SHA256SUMS")
[ "${#expected}" -eq 64 ] || fail "Missing or invalid SHA-256 checksum for $asset"

github --max-time 300 --output "$stage/devlab" "$releases/download/$tag/$asset"
case "$platform" in
    Linux:*) digest=$(sha256sum "$stage/devlab") ;;
    Darwin:*) digest=$(shasum -a 256 "$stage/devlab") ;;
esac
[ "${digest%% *}" = "$expected" ] || fail "SHA-256 check failed for $asset"

chmod 755 "$stage/devlab"
mv -f "$stage/devlab" "$destination"
printf 'Installed Kisuke %s at %s\n' "$tag" "$destination"
