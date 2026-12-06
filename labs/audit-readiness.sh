set -eu
mkdir -p /lab/bin /lab/www
printf 'ready\n' > /lab/www/ready
printf 'starting\n' > /lab/www/starting
exec httpd -f -p 127.0.0.1:8152 -h /lab/www
