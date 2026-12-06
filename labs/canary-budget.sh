set -eu
mkdir -p /lab/bin /lab/metrics
printf 'requests,errors\n100,3\n900,1\n' > /lab/metrics/healthy.csv
printf 'requests,errors\n80,0\n20,1\n' > /lab/metrics/boundary.csv
printf 'requests,errors\n100,1\n100,2\n' > /lab/metrics/regression.csv
printf 'requests,errors\n0,0\n' > /lab/metrics/empty.csv
printf 'requests,errors\n10,11\n' > /lab/metrics/invalid.csv
touch /lab/.ready
exec sleep infinity
