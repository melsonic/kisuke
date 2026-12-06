set -eu
mkdir -p /lab
cat > /lab/events <<'KISUKE_FIXTURE'
user=demo token=abc=123 route=/ready token_age=3
session=z request=abc auth_session=present
KISUKE_FIXTURE
cat > /lab/plain <<'KISUKE_FIXTURE'
event=ready port=8080
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
