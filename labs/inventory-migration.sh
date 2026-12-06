set -eu
mkdir -p /lab/bin /lab/fixtures
cat > /lab/fixtures/services.tsv <<'DATA'
service	enabled	port
worker	no	9030
api	yes	9010
gateway	yes	9020
DATA
cat > /lab/fixtures/edge.tsv <<'DATA'
service	enabled	port
zebra	yes	9040
alpha-api	yes	9050
except	no	9090
DATA
touch /lab/.ready
exec sleep infinity
