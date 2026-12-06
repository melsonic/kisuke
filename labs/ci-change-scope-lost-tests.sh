set -eu
mkdir -p /lab
cat > /lab/docs-only <<'KISUKE_FIXTURE'
docs/src/design.md
README.md
Cargo.lock.backup
KISUKE_FIXTURE
cat > /lab/source <<'KISUKE_FIXTURE'
src/app.rs
docs/notes.md
KISUKE_FIXTURE
cat > /lab/lock-only <<'KISUKE_FIXTURE'
Cargo.lock
KISUKE_FIXTURE
cat > /lab/tests-only <<'KISUKE_FIXTURE'
tests/smoke.rs
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
