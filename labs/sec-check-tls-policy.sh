set -eu
mkdir -p /lab
cat > /lab/scan.txt <<'KISUKE_FIXTURE'
edge TLSv1.0
api TLSv1.2
edge TLSv1.3
relay TLSv1.1
relay TLSv1.2
edge TLSv1.1
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
