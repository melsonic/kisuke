set -eu
mkdir -p /lab
cat > /lab/feed <<'KISUKE_FIXTURE'
#!/bin/sh
cat "$1"
KISUKE_FIXTURE
chmod +x /lab/feed
cat > /lab/classify <<'KISUKE_FIXTURE'
#!/bin/sh
/lab/feed "$1" | awk '$1 == "INFO" {n++} END {print n+0}'
KISUKE_FIXTURE
chmod +x /lab/classify
cat > /lab/app.log <<'KISUKE_FIXTURE'
INFO start
WARN retry
INFO done
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
