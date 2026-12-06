set -eu
mkdir -p /lab
cat > /lab/roles.txt <<'KISUKE_FIXTURE'
audit-view logs:read
audit-view settings:write
operator settings:write
audit-view metrics:read
operator logs:read
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
