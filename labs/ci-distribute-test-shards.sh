set -eu
mkdir -p /lab
cat > /lab/tests <<'KISUKE_FIXTURE'
alpha

beta
gamma
delta
epsilon
zeta
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
