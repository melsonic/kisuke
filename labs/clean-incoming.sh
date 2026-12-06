set -eu
mkdir -p /lab/incoming/batch /lab/archive
touch /lab/incoming/partial.tmp /lab/incoming/batch/retry.tmp
printf 'completed export\n' > /lab/incoming/batch/orders.csv
printf 'archived evidence\n' > /lab/archive/audit.tmp
touch /lab/.ready
exec sleep infinity
