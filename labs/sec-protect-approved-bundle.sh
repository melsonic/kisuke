set -eu
mkdir -p /lab
cat > /lab/good.policy <<'KISUKE_FIXTURE'
allowed=loopback
KISUKE_FIXTURE
cat > /lab/altered.policy <<'KISUKE_FIXTURE'
allowed=any
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
