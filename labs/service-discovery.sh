set -eu
mkdir -p /lab/inventory /lab/checkout
printf 'inventory\n' > /lab/inventory/health
printf 'checkout\n' > /lab/checkout/health
httpd -f -p 127.0.0.2:8130 -h /lab/inventory &
httpd -f -p 127.0.0.3:8130 -h /lab/checkout &
exec sleep infinity
