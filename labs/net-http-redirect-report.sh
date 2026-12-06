set -eu
mkdir -p /lab
mkdir -p /lab/www/docs
cat > /lab/www/docs/index.html <<'KISUKE_FIXTURE'
service manual
KISUKE_FIXTURE
exec httpd -f -p 127.0.0.1:8161 -h /lab/www
