set -eu
mkdir -p /lab
mkdir -p /lab/www
cat > /lab/www/health <<'KISUKE_FIXTURE'
up
KISUKE_FIXTURE
mkdir -p /lab/www/cgi-bin
cat > /lab/www/cgi-bin/phases <<'KISUKE_FIXTURE'
#!/bin/sh
mode=${QUERY_STRING:-flaky}
case "$mode" in flaky|busy|absent) ;; *) exit 1 ;; esac
count=$(cat "/tmp/$mode-count" 2>/dev/null || echo 0)
count=$((count+1))
echo "$count" > "/tmp/$mode-count"
if [ "$mode" = absent ]; then
    printf 'Status: 404 Not Found\r\nContent-Type: text/plain\r\n\r\nmissing\n'
elif [ "$mode" = busy ] || [ "$count" -lt 3 ]; then
    printf 'Status: 503 Service Unavailable\r\nContent-Type: text/plain\r\n\r\nwait\n'
else
    printf 'Content-Type: text/plain\r\n\r\nready\n'
fi
KISUKE_FIXTURE
chmod +x /lab/www/cgi-bin/phases
exec httpd -f -p 127.0.0.1:8170 -h /lab/www
