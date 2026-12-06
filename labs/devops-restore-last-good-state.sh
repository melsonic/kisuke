set -eu
mkdir -p /lab
mkdir -p /lab/snapshots
cat > /lab/snapshots/20260101.txt <<'KISUKE_FIXTURE'
offset=30
KISUKE_FIXTURE
mkdir -p /lab/snapshots
cat > /lab/snapshots/20260102.txt <<'KISUKE_FIXTURE'
offset=41
KISUKE_FIXTURE
mkdir -p /lab/snapshots
cat > /lab/snapshots/20260103.txt <<'KISUKE_FIXTURE'
offset=52
KISUKE_FIXTURE
(cd /lab/snapshots && sha256sum ./*.txt) > /lab/trusted.sha256
printf 'incomplete\n' > /lab/snapshots/20260103.txt
mkdir -p /lab/live
cat > /lab/live/state.txt <<'KISUKE_FIXTURE'
corrupt
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
