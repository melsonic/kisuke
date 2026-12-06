set -eu
mkdir -p /lab
cat > /lab/record-event <<'KISUKE_FIXTURE'
#!/bin/sh
printf "%s\n" "$2" > "$1"
KISUKE_FIXTURE
chmod +x /lab/record-event
touch /lab/.ready
exec sleep infinity
