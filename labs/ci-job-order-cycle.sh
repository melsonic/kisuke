set -eu
mkdir -p /lab
cat > /lab/graph <<'KISUKE_FIXTURE'
integration fixtures
fixtures checkout
lint checkout
KISUKE_FIXTURE
cat > /lab/order <<'KISUKE_FIXTURE'
checkout
lint
fixtures
integration
KISUKE_FIXTURE
cat > /lab/bad <<'KISUKE_FIXTURE'
checkout
integration
lint
fixtures
KISUKE_FIXTURE
cat > /lab/duplicate <<'KISUKE_FIXTURE'
checkout
lint
fixtures
fixtures
integration
KISUKE_FIXTURE
cat > /lab/extra <<'KISUKE_FIXTURE'
checkout
lint
fixtures
integration
other
KISUKE_FIXTURE
cat > /lab/cycle <<'KISUKE_FIXTURE'
integration fixtures
fixtures integration
KISUKE_FIXTURE
cat > /lab/cycle-order <<'KISUKE_FIXTURE'
fixtures
integration
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
