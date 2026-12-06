set -eu
mkdir -p /lab/candidates /lab/staged /lab/build
for build in a b c; do
    case "$build" in
        a) printf 'version=2.4.1\nstatus=ready\n' ;;
        b) printf 'version=2.4.0\nstatus=ready\n' ;;
        c) printf 'version=2.4.1\nstatus=incomplete\n' ;;
    esac > /lab/build/release.txt
    tar -cf "/lab/candidates/build-$build.tar" -C /lab/build release.txt
done
rm /lab/build/release.txt
rmdir /lab/build
cd /lab/candidates
sha256sum build-a.tar | sed 's/build-a.tar/app.tar/' > /lab/SHA256SUMS
touch /lab/.ready
exec sleep infinity
