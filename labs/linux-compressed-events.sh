set -eu
mkdir -p /lab
cat > /lab/events.log <<'KISUKE_FIXTURE'
OK batch-14
FAILED batch-11
OK batch-02
KISUKE_FIXTURE
printf 'FAILED batch-03\nFAILED batch-11\nOK batch-15\n' | gzip > /lab/events.log.1.gz
touch /lab/.ready
exec sleep infinity
