set -eu
mkdir -p /lab/release/bin /lab/release/config
cat > /lab/release/bin/service <<'SCRIPT'
#!/bin/sh
printf 'service version 2\n'
SCRIPT
chmod 755 /lab/release/bin/service
printf 'replicas=1\n' > /lab/release/config/service.env
touch /lab/.ready
exec sleep infinity
