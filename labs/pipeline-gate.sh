set -eu
mkdir -p /lab/bin /lab/input
printf 'ready\n' > /lab/input/good.txt
printf 'blocked\n' > /lab/input/bad.txt
cat > /lab/bin/test-release <<'SCRIPT'
#!/bin/sh
set -eu
test "$(cat "$1")" = ready
SCRIPT
chmod +x /lab/bin/test-release
touch /lab/.ready
exec sleep infinity
