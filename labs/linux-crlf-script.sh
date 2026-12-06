set -eu
mkdir -p /lab
printf '#!/bin/sh\r\necho nightly-ready\r\n' > /lab/nightly
chmod 755 /lab/nightly
touch /lab/.ready
exec sleep infinity
