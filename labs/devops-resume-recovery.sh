set -eu
mkdir -p /lab
mkdir -p /lab/bin
cat > /lab/plan.txt <<'KISUKE_FIXTURE'
mount-volume
rebuild-index
reopen-ingest
KISUKE_FIXTURE
mkdir -p /lab/bin
cat > /lab/bin/step <<'KISUKE_FIXTURE'
#!/bin/sh
echo "$1" >> /tmp/attempts
[ "$1" != rebuild-index ] || [ -f /tmp/rebuild-allowed ]
KISUKE_FIXTURE
chmod +x /lab/bin/step
touch /lab/.ready
exec sleep infinity
