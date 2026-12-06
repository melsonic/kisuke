set -eu
mkdir -p /lab/primary /lab/replica /lab/bin
printf 'primary\n' > /lab/primary/health
printf 'replica\n' > /lab/replica/health
httpd -f -p 127.0.0.1:8140 -h /lab/primary &
httpd -f -p 127.0.0.1:8141 -h /lab/replica &
exec sleep infinity
