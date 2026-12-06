set -eu
mkdir -p /lab
mkdir -p /lab/output
cat > /lab/output/junit.xml <<'KISUKE_FIXTURE'
<testsuite name="smoke" tests="1" failures="0"/>
KISUKE_FIXTURE
cat > /lab/publisher.env <<'KISUKE_FIXTURE'
REPORT_PATH=/lab/junit.xml
KISUKE_FIXTURE
cat > /lab/runner.log <<'KISUKE_FIXTURE'
artifact upload: /lab/junit.xml: no matching files
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
