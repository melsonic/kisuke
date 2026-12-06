set -eu
mkdir -p /lab
mkdir -p /lab/tools
cat > /lab/tools/dagger <<'KISUKE_FIXTURE'
#!/bin/sh
printf '%s\n' "$0" "$@"
KISUKE_FIXTURE
chmod +x /lab/tools/dagger
cat > /lab/check-generated <<'KISUKE_FIXTURE'
#!/bin/sh
dagger check
KISUKE_FIXTURE
chmod +x /lab/check-generated
cat > /lab/job.log <<'KISUKE_FIXTURE'
checks passed; generated SDK diff remained in the workspace
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
