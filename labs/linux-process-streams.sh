set -eu
mkdir -p /lab
cat > /lab/worker.sh <<'KISUKE_FIXTURE'
printf 'processed 4 jobs\n'
printf 'retry scheduled\n' >&2
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
