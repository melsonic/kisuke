set -eu
mkdir -p /lab
mkdir -p /lab/www/cgi-bin
cat > /lab/www/cgi-bin/report <<'KISUKE_FIXTURE'
#!/bin/sh
printf 'Content-Type: text/plain\r\n\r\n%s\n' "$QUERY_STRING"
KISUKE_FIXTURE
chmod +x /lab/www/cgi-bin/report
exec httpd -f -p 127.0.0.1:8167 -h /lab/www
