set -eu
mkdir -p /lab
cat > /lab/certificate-inventory.txt <<'KISUKE_FIXTURE'
2027-08-14 gateway
2026-12-09 telemetry
2027-01-07 status
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
