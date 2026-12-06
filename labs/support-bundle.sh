set -eu
mkdir -p /lab/service/config /lab/service/logs /lab/service/cache /lab/service/private
printf 'mode=production\n' > /lab/service/config/app.conf
printf 'started worker\n' > /lab/service/logs/worker.log
printf 'cache contents\n' > /lab/service/cache/index
printf 'internal notes\n' > /lab/service/private/notes
touch /lab/.ready
exec sleep infinity
