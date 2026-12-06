set -eu
mkdir -p /lab
cat > /lab/trusted-hosts <<'KISUKE_FIXTURE'
west-builder h17
west-builder-2 h92
ops-console h44
west-builder h63
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
