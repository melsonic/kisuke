set -eu
mkdir -p /lab
mkdir -p /lab/hooks
cat > /lab/hooks/collect <<'KISUKE_FIXTURE'
approved collector
KISUKE_FIXTURE
mkdir -p /lab/hooks
cat > /lab/hooks/publish <<'KISUKE_FIXTURE'
approved publisher
KISUKE_FIXTURE
(cd /lab/hooks && sha256sum collect publish) > /lab/trusted.sha256
printf 'unapproved fixture\n' > /lab/hooks/publish
chmod 755 /lab/hooks/*
mkdir /lab/quarantine
touch /lab/.ready
exec sleep infinity
