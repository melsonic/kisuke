set -eu
mkdir -p /lab/releases/v1 /lab/releases/v2
printf 'v1\n' > /lab/releases/v1/version
printf 'ready\n' > /lab/releases/v1/health
printf 'v2\n' > /lab/releases/v2/version
printf 'draining\n' > /lab/releases/v2/health
ln -s /lab/releases/v2 /lab/current
httpd -f -p 127.0.0.1:8090 -h /lab &
exec sleep infinity
