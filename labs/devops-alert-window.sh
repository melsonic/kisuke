set -eu
mkdir -p /lab
mkdir -p /lab/bin
cat > /lab/outage <<'KISUKE_FIXTURE'
1000 1
20 3
20 3
20 3
KISUKE_FIXTURE
cat > /lab/spike <<'KISUKE_FIXTURE'
10 3
900 0
90 0
KISUKE_FIXTURE
cat > /lab/boundary <<'KISUKE_FIXTURE'
60 2
20 2
20 1
KISUKE_FIXTURE
cat > /lab/short <<'KISUKE_FIXTURE'
10 9
10 9
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
