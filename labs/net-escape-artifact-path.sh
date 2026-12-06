set -eu
mkdir -p /lab
mkdir -p /lab/www
printf 'incident audit notes\n' > '/lab/www/audit notes.txt'
cat > /lab/fetch-report <<'KISUKE_FIXTURE'
#!/bin/sh
wget -qO- http://127.0.0.1:8163/audit-notes.txt
KISUKE_FIXTURE
chmod +x /lab/fetch-report
exec httpd -f -p 127.0.0.1:8163 -h /lab/www
