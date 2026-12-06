set -eu
mkdir -p /lab
cat > /lab/worker.crontab <<'KISUKE_FIXTURE'
*/10 7-10 * * * /lab/collect
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
