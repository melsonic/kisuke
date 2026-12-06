set -eu
mkdir -p /lab
cat > /lab/gateway.log <<'KISUKE_FIXTURE'
2026-01-09T10:02:00Z timeout budget exceeded
2026-01-09T10:04:00Z traffic normal
KISUKE_FIXTURE
cat > /lab/indexer.log <<'KISUKE_FIXTURE'
2026-01-09T10:03:00Z worker restored
2026-01-09T10:01:00Z queue rising
2026-01-09T10:04:00Z traffic normal
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
