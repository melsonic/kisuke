set -eu
mkdir -p /lab
cat > /lab/request.txt <<'KISUKE_FIXTURE'
GET /health HTTP/1.1
Authorization: Bearer training-only
X-Request-ID: a13e
Cookie: demo=training
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
