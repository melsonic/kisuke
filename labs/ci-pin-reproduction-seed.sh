set -eu
mkdir -p /lab
cat > /lab/failure.log <<'KISUKE_FIXTURE'
profile=unit seed=991 outcome=PASSED
profile=integration seed=38017 outcome=FAILED
profile=integration seed=220 outcome=PASSED
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
