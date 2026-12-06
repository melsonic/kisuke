set -eu
mkdir -p /lab
cat > /lab/collector.env <<'KISUKE_FIXTURE'
MODE=diagnostic
SAMPLE_TOKEN=example-only
KISUKE_FIXTURE
chmod 644 /lab/collector.env
touch /lab/.ready
exec sleep infinity
