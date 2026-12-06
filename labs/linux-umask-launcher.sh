set -eu
mkdir -p /lab
cat > /lab/export <<'KISUKE_FIXTURE'
#!/bin/sh
mkdir "$1"
printf "ledger\n" > "$1/result"
KISUKE_FIXTURE
chmod +x /lab/export
touch /lab/.ready
exec sleep infinity
