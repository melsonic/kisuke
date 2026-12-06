set -eu
mkdir -p /lab
mkdir -p /lab/bin
cat > /lab/bin/helper <<'KISUKE_FIXTURE'
synthetic helper fixture
KISUKE_FIXTURE
chmod 4755 /lab/bin/helper
touch /lab/.ready
exec sleep infinity
