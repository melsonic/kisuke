set -eu
mkdir -p /lab/orders /lab/catalog
printf 'orders\n' > /lab/orders/health
printf 'catalog\n' > /lab/catalog/health
httpd -f -p 127.0.0.1:8120 -h /lab/orders &
httpd -f -p 127.0.0.1:8121 -h /lab/catalog &
exec sleep infinity
