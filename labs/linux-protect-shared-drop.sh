set -eu
mkdir -p /lab
mkdir -p /lab/drop
cat > /lab/drop/handoff.txt <<'KISUKE_FIXTURE'
night batch
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
