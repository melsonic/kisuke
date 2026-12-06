set -eu
mkdir -p /lab/public /lab/ops /lab/combined /usr/local/bin
printf 'storefront\n' > /lab/public/index.html
printf 'queue_depth 7\n' > /lab/ops/metrics
cp /lab/public/index.html /lab/ops/metrics /lab/combined/
printf '127.0.0.1:8070 /lab/combined\n' > /lab/public-listener
printf '127.0.0.1:8071 /lab/combined\n' > /lab/ops-listener
cat > /usr/local/bin/restart-listeners <<'SCRIPT'
#!/bin/sh
set -eu
cd /lab
for name in public ops; do
    read -r address root < "$name-listener"
    test -d "$root"
    if [ -f "$name.pid" ]; then
        old_pid=$(cat "$name.pid")
        if kill "$old_pid" 2>/dev/null; then
            attempts=0
            while kill -0 "$old_pid" 2>/dev/null; do
                attempts=$((attempts + 1))
                test "$attempts" -lt 20
                sleep 0.05
            done
        fi
    fi
    nohup httpd -f -p "$address" -h "$root" </dev/null >/dev/null 2>&1 &
    echo "$!" > "$name.pid"
done
SCRIPT
chmod +x /usr/local/bin/restart-listeners
restart-listeners
exec sleep infinity
