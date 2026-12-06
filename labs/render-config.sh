set -eu
mkdir -p /lab/environments
printf 'port=@PORT@\nlog_level=@LOG_LEVEL@\n' > /lab/service.template
printf 'PORT=8080\nLOG_LEVEL=info\n' > /lab/environments/production.env
printf 'PORT=8081\nLOG_LEVEL=debug\n' > /lab/environments/staging.env
touch /lab/.ready
exec sleep infinity
