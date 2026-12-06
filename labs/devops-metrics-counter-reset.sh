set -eu
mkdir -p /lab
mkdir -p /lab/bin
cat > /lab/restarted <<'KISUKE_FIXTURE'
120
128
5
9
3
3
KISUKE_FIXTURE
cat > /lab/steady <<'KISUKE_FIXTURE'
40
45
45
53
KISUKE_FIXTURE
cat > /lab/single <<'KISUKE_FIXTURE'
5
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
