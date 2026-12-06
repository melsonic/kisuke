set -eu
mkdir -p /lab
mkdir -p /lab/baseline
cat > /lab/baseline/agent.conf <<'KISUKE_FIXTURE'
enabled=yes
KISUKE_FIXTURE
mkdir -p /lab/baseline
cat > /lab/baseline/network.conf <<'KISUKE_FIXTURE'
listen=loopback
KISUKE_FIXTURE
(cd /lab/baseline && sha256sum agent.conf network.conf) > /lab/manifest.sha256
printf 'listen=all\n' > /lab/baseline/network.conf
touch /lab/.ready
exec sleep infinity
