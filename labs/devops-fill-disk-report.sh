set -eu
mkdir -p /lab
cat > /lab/usage.txt <<'KISUKE_FIXTURE'
9600 /var/spool
820 /var/log
22000 /var/cache/indexer
7300 /var/lib/batch
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
