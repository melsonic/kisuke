set -eu
mkdir -p /lab
mkdir -p /lab/tools
cat > /lab/tools/dagger <<'KISUKE_FIXTURE'
#!/bin/sh
printf '%s\n' "$0" "$@"
KISUKE_FIXTURE
chmod +x /lab/tools/dagger
cat > /lab/export-junit <<'KISUKE_FIXTURE'
#!/bin/sh
dagger api call checks junit contents
KISUKE_FIXTURE
chmod +x /lab/export-junit
cat > /lab/runner.log <<'KISUKE_FIXTURE'
artifacts/junit.xml: no matching host file
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
