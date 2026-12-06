set -eu
mkdir -p /lab
cat > /lab/credentials.txt <<'KISUKE_FIXTURE'
agent-primary active
agent-temp active
agent-temp-backup active
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
