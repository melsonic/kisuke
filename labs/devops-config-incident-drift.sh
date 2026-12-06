set -eu
mkdir -p /lab
mkdir -p /lab/bin
cat > /lab/baseline.env <<'KISUKE_FIXTURE'
BANNER=old=yes
REGION=eu
LEGACY=on
KISUKE_FIXTURE
cat > /lab/incident.env <<'KISUKE_FIXTURE'
TRACE=off
REGION=eu
BANNER=new=yes
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
