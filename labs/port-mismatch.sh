set -eu
mkdir -p /lab/www /usr/local/bin
printf '8081\n' > /lab/port
printf 'healthy\n' > /lab/www/health
cat > /usr/local/bin/restart-web <<'SCRIPT'
#!/bin/sh
set -eu
cd /lab
read -r port < port
case "$port" in
    ''|*[!0-9]*) echo 'Expected a numeric port in /lab/port' >&2; exit 1 ;;
esac
if [ -f web.pid ]; then
    old_pid=$(cat web.pid)
    if kill "$old_pid" 2>/dev/null; then
        attempts=0
        while kill -0 "$old_pid" 2>/dev/null; do
            attempts=$((attempts + 1))
            if [ "$attempts" -ge 20 ]; then
                echo 'The previous server did not stop' >&2
                exit 1
            fi
            sleep 0.05
        done
    fi
    rm -f web.pid
fi
nohup httpd -f -p "127.0.0.1:$port" -h /lab/www </dev/null >/dev/null 2>&1 &
echo "$!" > web.pid
SCRIPT
chmod +x /usr/local/bin/restart-web
restart-web
exec sleep infinity
