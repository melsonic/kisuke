set -eu
mkdir -p /lab/www /lab/fixtures
printf 'storefront\n' > /lab/www/index.html
printf 'ready\n' > /lab/fixtures/healthz
exec httpd -f -p 127.0.0.1:8150 -h /lab/www
