set -eu
mkdir -p /lab/logs /lab/archive
printf 'started\nprocessed batch 28\nstopped\n' > /lab/logs/worker.log
chmod 640 /lab/logs/worker.log
touch /lab/.ready
exec sleep infinity
