set -eu
mkdir -p /lab
mkdir -p /lab/results/linux
cat > /lab/results/linux/test.log <<'KISUKE_FIXTURE'
fixture
KISUKE_FIXTURE
mkdir -p /lab/results/linux
cat > /lab/results/linux/junit.xml <<'KISUKE_FIXTURE'
fixture
KISUKE_FIXTURE
mkdir -p /lab/results/mac
cat > /lab/results/mac/junit.xml <<'KISUKE_FIXTURE'
fixture
KISUKE_FIXTURE
mkdir -p /lab/results/mac
cat > /lab/results/mac/output.bin <<'KISUKE_FIXTURE'
fixture
KISUKE_FIXTURE
mkdir -p /lab/results/linux
cat > /lab/results/linux/.local.log <<'KISUKE_FIXTURE'
fixture
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
