set -eu
mkdir -p /lab/www /lab/download
printf daily- > /lab/download/report.txt
cat > /lab/www/report.txt <<'KISUKE_FIXTURE'
daily-export
KISUKE_FIXTURE
exec httpd -f -p 127.0.0.1:8160 -h /lab/www
