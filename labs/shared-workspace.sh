set -eu
addgroup buildteam
adduser -D runner
addgroup runner buildteam
mkdir -p /lab/workspace
chmod 755 /lab/workspace
touch /lab/.ready
exec sleep infinity
