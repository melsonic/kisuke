set -eu
mkdir -p /lab
mkdir -p /lab/jobs
cat > /lab/jobs/pass <<'KISUKE_FIXTURE'
#!/bin/sh
echo irrelevant; exit 0
KISUKE_FIXTURE
chmod +x /lab/jobs/pass
mkdir -p /lab/jobs
cat > /lab/jobs/fail <<'KISUKE_FIXTURE'
#!/bin/sh
echo irrelevant >&2; exit 2
KISUKE_FIXTURE
chmod +x /lab/jobs/fail
cat > /lab/matrix <<'KISUKE_FIXTURE'
/lab/jobs/pass
/lab/jobs/fail
/lab/jobs/pass
KISUKE_FIXTURE
cat > /lab/healthy <<'KISUKE_FIXTURE'
/lab/jobs/pass
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
