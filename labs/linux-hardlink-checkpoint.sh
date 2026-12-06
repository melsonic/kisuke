set -eu
mkdir -p /lab
mkdir -p /lab/current
cat > /lab/current/checkpoint <<'KISUKE_FIXTURE'
offset=47
KISUKE_FIXTURE
mkdir -p /lab/recovery
touch /lab/.ready
exec sleep infinity
