set -eu
mkdir -p /lab
cat > /lab/run-watchdog <<'KISUKE_FIXTURE'
#!/bin/sh
./check $*
KISUKE_FIXTURE
chmod +x /lab/run-watchdog
mkdir -p /lab/agent
cat > /lab/agent/check <<'KISUKE_FIXTURE'
#!/bin/sh
printf "%s\n" "$(cat target)" "$#" "$@"
KISUKE_FIXTURE
chmod +x /lab/agent/check
mkdir -p /lab/agent
cat > /lab/agent/target <<'KISUKE_FIXTURE'
collector=ready
KISUKE_FIXTURE
cat > /lab/service.log <<'KISUKE_FIXTURE'
watchdog: ./check: not found
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
