set -eu
mkdir -p /lab
cat > /lab/choose-bundle <<'KISUKE_FIXTURE'
#!/bin/sh
echo "fixtures-$1.tar"
KISUKE_FIXTURE
chmod +x /lab/choose-bundle
touch /lab/.ready
exec sleep infinity
