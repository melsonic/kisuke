set -eu
mkdir -p /lab
cat > /lab/expected <<'KISUKE_FIXTURE'
core
edge
proxy
relay
KISUKE_FIXTURE
cat > /lab/heartbeats <<'KISUKE_FIXTURE'
edge 90
edge 160
core 100
proxy 40
unknown 150
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
