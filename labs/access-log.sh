set -eu
mkdir -p /lab/logs
cat > /lab/logs/access.log <<'LOG'
2026-04-08T10:14:01 GET /catalog 200
2026-04-08T10:14:02 GET /catalog 503
2026-04-08T10:14:03 POST /orders 502
2026-04-08T10:14:04 GET /health 200
2026-04-08T10:14:05 GET /catalog 504
2026-04-08T10:14:06 GET /assets/logo.svg 404
2026-04-08T10:14:07 POST /orders 503
2026-04-08T10:14:08 GET /catalog 503
2026-04-08T10:14:09 GET /health 500
2026-04-08T10:14:10 POST /orders 201
LOG
touch /lab/.ready
exec sleep infinity
