set -eu
mkdir -p /lab
cat > /lab/sockets.txt <<'KISUKE_FIXTURE'
127.0.0.1:8050 health-check
0.0.0.0:9014 metrics-worker
127.0.0.1:8000 socket-agent
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
