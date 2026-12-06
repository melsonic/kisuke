set -eu
mkdir -p /lab
mkdir -p /lab/active
mkdir -p /lab/recovery
cat > /lab/recovery/thresholds.txt <<'KISUKE_FIXTURE'
latency_ms=250
error_percent=2
KISUKE_FIXTURE
cat > /lab/monitor.log <<'KISUKE_FIXTURE'
monitor: /lab/active/thresholds.txt: no such file
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
