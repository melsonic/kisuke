set -eu
mkdir -p /lab
cat > /lab/policy <<'KISUKE_FIXTURE'
audit read-logs
collector read-metrics
operator read-logs
KISUKE_FIXTURE
cat > /lab/observed <<'KISUKE_FIXTURE'
audit read-logs
audit write-settings
collector read-metrics
audit write-settings
KISUKE_FIXTURE
cat > /lab/empty <<'KISUKE_FIXTURE'

KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
