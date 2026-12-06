set -eu
mkdir -p /lab
cat > /lab/east.txt <<'KISUKE_FIXTURE'
relay-2

api-1
cache-1
KISUKE_FIXTURE
cat > /lab/west.txt <<'KISUKE_FIXTURE'
proxy-1
api-1
relay-2
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
