set -eu
mkdir -p /lab/bin
cat > /lab/release.env <<'CONFIG'
APP_ENV=staging
LOG_LEVEL=debug
WORKERS=2
CONFIG
cat > /lab/bin/validate-release <<'SCRIPT'
#!/bin/sh
set -eu
config=/lab/release.env
for setting in APP_ENV=production LOG_LEVEL=info WORKERS=4; do
    grep -Fxq "$setting" "$config" || { echo "Expected $setting" >&2; exit 1; }
done
test "$(grep -Ec '^(APP_ENV|LOG_LEVEL|WORKERS)=' "$config")" -eq 3
echo 'release ready'
SCRIPT
chmod +x /lab/bin/validate-release
touch /lab/.ready
exec sleep infinity
