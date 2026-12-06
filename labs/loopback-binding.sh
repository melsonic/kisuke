set -eu
mkdir -p /lab/api /usr/local/bin
printf 'catalog-api\n' > /lab/api/health
printf '127.0.0.1\n' > /lab/api-address
cat > /usr/local/bin/restart-api <<'SCRIPT'
#!/bin/sh
set -eu
read -r address < /lab/api-address
if [ -f /lab/api.pid ]; then
    kill "$(cat /lab/api.pid)" 2>/dev/null || :
fi
nohup httpd -f -p "$address:8060" -h /lab/api </dev/null >/dev/null 2>&1 &
echo "$!" > /lab/api.pid
SCRIPT
chmod +x /usr/local/bin/restart-api
restart-api
exec sleep infinity
