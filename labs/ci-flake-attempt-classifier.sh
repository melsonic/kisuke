set -eu
mkdir -p /lab
cat > /lab/run.log <<'KISUKE_FIXTURE'
smoke PASS
parser FAIL
query FAIL
query PASS
parser PASS
parser FAIL
KISUKE_FIXTURE
cat > /lab/empty <<'KISUKE_FIXTURE'

KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
