set -eu
mkdir -p /lab
cat > /lab/valid <<'KISUKE_FIXTURE'
collector allow

index deny
KISUKE_FIXTURE
cat > /lab/duplicate <<'KISUKE_FIXTURE'
collector allow
other allow
other deny
KISUKE_FIXTURE
cat > /lab/invalid <<'KISUKE_FIXTURE'
collector allow
other maybe
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
