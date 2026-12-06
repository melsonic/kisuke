set -eu
mkdir -p /lab
mkdir -p /lab/www
cat > /lab/www/health <<'KISUKE_FIXTURE'
up
KISUKE_FIXTURE
mkdir -p /lab/www/cgi-bin
cat > /lab/www/cgi-bin/callback <<'KISUKE_FIXTURE'
#!/bin/sh
printf 'Content-Type: text/plain\r\n\r\n'
if [ "${REQUEST_METHOD:-}" = POST ] && [ "${CONTENT_TYPE:-}" = application/x-www-form-urlencoded ]; then
    printf 'accepted %s\n' "$(cat)"
else
    printf 'wrong request\n'
fi
KISUKE_FIXTURE
chmod +x /lab/www/cgi-bin/callback
exec httpd -f -p 127.0.0.1:8168 -h /lab/www
