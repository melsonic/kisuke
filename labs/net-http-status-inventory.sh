set -eu
mkdir -p /lab
mkdir -p /lab/www
cat > /lab/www/health <<'KISUKE_FIXTURE'
up
KISUKE_FIXTURE
mkdir -p /lab/www/docs
cat > /lab/www/docs/index.html <<'KISUKE_FIXTURE'
manual
KISUKE_FIXTURE
mkdir -p /lab/www/private
cat > /lab/www/private/item <<'KISUKE_FIXTURE'
private
KISUKE_FIXTURE
mkdir -p /lab/www
cat > /lab/www/httpd.conf <<'KISUKE_FIXTURE'
/private:monitor:training-key
KISUKE_FIXTURE
exec httpd -f -p 127.0.0.1:8165 -h /lab/www
