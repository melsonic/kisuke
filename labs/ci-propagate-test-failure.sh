set -eu
mkdir -p /lab
cat > /lab/run-tests <<'KISUKE_FIXTURE'
#!/bin/sh
/lab/suite "$1"
echo completed
KISUKE_FIXTURE
chmod +x /lab/run-tests
cat > /lab/suite <<'KISUKE_FIXTURE'
#!/bin/sh
if [ "$1" = passing ]; then echo pass; else echo failed; exit 7; fi
KISUKE_FIXTURE
chmod +x /lab/suite
touch /lab/.ready
exec sleep infinity
