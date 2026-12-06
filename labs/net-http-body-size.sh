set -eu
mkdir -p /lab
mkdir -p /lab/www
printf 'A\000B\377\n' > /lab/www/payload
mkdir -p /lab/www
cat > /lab/www/health <<'KISUKE_FIXTURE'
up
KISUKE_FIXTURE
exec httpd -f -p 127.0.0.1:8162 -h /lab/www
