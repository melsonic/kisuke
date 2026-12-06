set -eu
mkdir -p /lab
mkdir -p /lab/www
cat > /lab/www/snapshot <<'KISUKE_FIXTURE'
current snapshot
KISUKE_FIXTURE
mkdir -p /lab/www
cat > /lab/www/stale <<'KISUKE_FIXTURE'
outdated snapshot
KISUKE_FIXTURE
exec httpd -f -p 127.0.0.1:8169 -h /lab/www
