set -eu
mkdir -p /lab
cat > /lab/runner <<'KISUKE_FIXTURE'
#!/bin/sh
p=$1; mode=$2; n=$(cat "$p"); n=$((n+1)); echo "$n" > "$p"; case "$mode" in fail) exit 9;; outage) exit 75;; intermittent) if [ "$n" -lt 2 ]; then exit 75; fi; echo ready;; esac
KISUKE_FIXTURE
chmod +x /lab/runner
touch /lab/.ready
exec sleep infinity
