set -eu
addgroup report-readers
mkdir -p /lab/reports
printf 'region,requests\nwest,42\n' > /lab/reports/daily.csv
chmod 644 /lab/reports/daily.csv
touch /lab/.ready
exec sleep infinity
