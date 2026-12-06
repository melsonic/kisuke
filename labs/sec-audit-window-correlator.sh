set -eu
mkdir -p /lab
cat > /lab/events <<'KISUKE_FIXTURE'
0 DENIED test-a
15 DENIED test-b
40 DENIED test-a
52 DENIED test-b
60 DENIED test-a
75 ALLOWED test-b
80 DENIED test-b
200 DENIED test-b
KISUKE_FIXTURE
cat > /lab/none <<'KISUKE_FIXTURE'
0 DENIED source
30 ALLOWED source
40 DENIED source
61 DENIED source
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
