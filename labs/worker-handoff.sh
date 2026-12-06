set -eu
mkdir -p /lab/run
sleep 86401 &
retired=$!
sleep 86402 &
current=$!
printf '%s\n' "$retired" > /lab/run/retired.pid
printf '%s\n' "$current" > /lab/run/current.pid
printf '%s\n' "$retired" > /lab/run/worker.pid
touch /lab/.ready
# Keep the shell as the parent so it can reap either worker after a signal.
sleep infinity &
wait
