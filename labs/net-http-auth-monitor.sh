set -eu
mkdir -p /lab
mkdir -p /lab/www/metrics
cat > /lab/www/metrics/report <<'KISUKE_FIXTURE'
queue_depth=7
KISUKE_FIXTURE
mkdir -p /lab/www
cat > /lab/www/health <<'KISUKE_FIXTURE'
up
KISUKE_FIXTURE
mkdir -p /lab/www
cat > /lab/www/httpd.conf <<'KISUKE_FIXTURE'
/metrics:monitor:training-key
KISUKE_FIXTURE
cat > /lab/monitor.env <<'KISUKE_FIXTURE'
MONITOR_USER=monitor
MONITOR_PASSWORD=training-key
KISUKE_FIXTURE
cat > /lab/monitor <<'KISUKE_FIXTURE'
#!/bin/sh
wget -qO- http://127.0.0.1:8164/metrics/report
KISUKE_FIXTURE
chmod +x /lab/monitor
exec httpd -f -p 127.0.0.1:8164 -h /lab/www
