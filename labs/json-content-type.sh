set -eu
mkdir -p /lab/www
printf '{"state":"ready"}\n' > /lab/www/status.data
printf '.data:text/plain\n' > /lab/httpd.conf
echo "$$" > /lab/httpd.pid
exec httpd -f -p 127.0.0.1:8151 -h /lab/www -c /lab/httpd.conf
