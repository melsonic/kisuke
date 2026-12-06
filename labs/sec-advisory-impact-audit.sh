set -eu
mkdir -p /lab
cat > /lab/inventory.txt <<'KISUKE_FIXTURE'
reports telemetry-parser 2.4.1
api image-parser 2.4.1
queue telemetry-parser 2.4.0
reports telemetry-parser 2.4.0
relay telemetry-parser 2.4.2
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
