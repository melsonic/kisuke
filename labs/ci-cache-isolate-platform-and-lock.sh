set -eu
mkdir -p /lab
cat > /lab/deps-a.lock <<'KISUKE_FIXTURE'
parser=1.1.0
KISUKE_FIXTURE
cat > /lab/deps-b.lock <<'KISUKE_FIXTURE'
parser=1.2.0
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
