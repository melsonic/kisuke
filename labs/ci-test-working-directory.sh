set -eu
mkdir -p /lab
cat > /lab/test <<'KISUKE_FIXTURE'
#!/bin/sh
/lab/checkout/integration/verify $*
KISUKE_FIXTURE
chmod +x /lab/test
mkdir -p /lab/checkout/integration
cat > /lab/checkout/integration/verify <<'KISUKE_FIXTURE'
#!/bin/sh
set -e
cat fixtures/settings
printf "%s\n" "$#" "$@"
KISUKE_FIXTURE
chmod +x /lab/checkout/integration/verify
mkdir -p /lab/checkout/integration/fixtures
cat > /lab/checkout/integration/fixtures/settings <<'KISUKE_FIXTURE'
fixture-ready
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
