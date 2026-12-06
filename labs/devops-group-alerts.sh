set -eu
mkdir -p /lab
cat > /lab/alerts.txt <<'KISUKE_FIXTURE'
queue FIRING
api FIRING
queue OK
edge FIRING
api OK
api FIRING
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
