set -eu
mkdir -p /lab
mkdir -p /lab/project
cat > /lab/project/dagger.toml <<'KISUKE_FIXTURE'
[modules.verify]
source = "./tools/verify"

[modules.probe]
source = "./ci/probe"
KISUKE_FIXTURE
mkdir -p /lab/project/ci/verify
cat > /lab/project/ci/verify/dagger.json <<'KISUKE_FIXTURE'
{"name":"verify","sdk":{"source":"typescript"}}
KISUKE_FIXTURE
mkdir -p /lab/project/ci/probe
cat > /lab/project/ci/probe/dagger.json <<'KISUKE_FIXTURE'
{"name":"probe","sdk":{"source":"typescript"}}
KISUKE_FIXTURE
cat > /lab/runner.log <<'KISUKE_FIXTURE'
dagger check: local module source ./tools/verify was not found
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
