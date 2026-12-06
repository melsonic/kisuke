set -eu
mkdir -p /lab
cat > /lab/run.log <<'KISUKE_FIXTURE'
00:01 checkout PASSED
00:04 lint PASSED
00:06 integration FAILED
00:08 packaging SKIPPED
00:10 cleanup FAILED
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
