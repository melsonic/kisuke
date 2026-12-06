set -eu
mkdir -p /lab
cat > /lab/increment <<'KISUKE_FIXTURE'
#!/bin/sh
set -eu
number=$(cat "$1")
sleep 0.05
printf '%s\n' "$((number + 1))" > "$1"
KISUKE_FIXTURE
chmod +x /lab/increment
touch /lab/.ready
exec sleep infinity
