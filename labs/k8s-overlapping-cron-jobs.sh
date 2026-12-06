set -eu
mkdir -p /lab
cat > /lab/diagnostics.txt <<'KISUKE_FIXTURE'
scheduler event: inventory job still active when next scheduled run started; team policy says skip overlap
KISUKE_FIXTURE
cat > /lab/cronjob.yaml <<'KISUKE_FIXTURE'
apiVersion: batch/v1
kind: CronJob
metadata:
  name: inventory
  namespace: operations
spec:
  schedule: 15 2 * * *
  timeZone: Etc/UTC
  concurrencyPolicy: Allow
  successfulJobsHistoryLimit: 3
  failedJobsHistoryLimit: 3
  jobTemplate:
    spec:
      template:
        metadata:
          labels:
            app: inventory
        spec:
          containers:
          - name: inventory
            image: example.invalid/inventory:1.4.0
          restartPolicy: Never
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
