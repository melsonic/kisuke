set -eu
mkdir -p /lab
cat > /lab/timings.txt <<'KISUKE_FIXTURE'
/api 100
/health 7
/api 24
/health 2
/api 1000
KISUKE_FIXTURE
cat > /lab/edge.txt <<'KISUKE_FIXTURE'
/list 19
/list 18
/list 17
/list 16
/list 15
/list 14
/list 13
/list 12
/list 11
/list 10
/list 9
/list 8
/list 7
/list 6
/list 5
/list 4
/list 3
/list 2
/list 1
/list 500
KISUKE_FIXTURE
cat > /lab/empty.txt <<'KISUKE_FIXTURE'

KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
