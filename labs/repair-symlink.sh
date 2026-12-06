set -eu
mkdir -p /lab/config
printf 'mode=production\n' > /lab/config/service.conf
ln -s config/retired.conf /lab/service.conf
touch /lab/.ready
exec sleep infinity
