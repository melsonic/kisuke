set -eu
mkdir -p /lab
mkdir -p /lab/bin
cat > /lab/growing <<'KISUKE_FIXTURE'
10
100
104
110
9
KISUKE_FIXTURE
cat > /lab/spiky <<'KISUKE_FIXTURE'
110
9
105
103
8
120
KISUKE_FIXTURE
cat > /lab/edge <<'KISUKE_FIXTURE'
100
100
100
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
