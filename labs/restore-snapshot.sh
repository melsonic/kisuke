set -eu
mkdir -p /lab/source/config /lab/source/data /lab/restore
printf 'environment=production\nreplicas=3\n' > /lab/source/config/service.env
printf 'sku,quantity\nA-101,8\nB-207,15\n' > /lab/source/data/inventory.csv
printf 'Do not include runtime logs in the snapshot.\n' > /lab/source/service.log
printf 'environment=maintenance\nreplicas=0\n' > /lab/restore/stale.env
touch /lab/.ready
exec sleep infinity
