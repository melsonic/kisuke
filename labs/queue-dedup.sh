set -eu
mkdir -p /lab/bin /lab/fixtures
cat > /lab/fixtures/jobs <<'DATA'
id,state
job-a,queued
job-z,queued
job-b,queued
job-a,done
job-c,queued
job-b,failed
job-d,done
job-d,queued
DATA
cat > /lab/fixtures/only-finished <<'DATA'
id,state
cleanup,queued
cleanup,done
export,failed
DATA
touch /lab/.ready
exec sleep infinity
