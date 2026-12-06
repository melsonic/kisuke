set -eu
mkdir -p /lab
cat > /lab/diagnostics.txt <<'KISUKE_FIXTURE'
batch incident: repeated failures on one partition consumed the Job's global backoff limit before healthy partitions ran
KISUKE_FIXTURE
cat > /lab/job.yaml <<'KISUKE_FIXTURE'
apiVersion: batch/v1
kind: Job
metadata:
  name: reindex
  namespace: operations
spec:
  completions: 6
  parallelism: 6
  backoffLimit: 2
  template:
    metadata:
      labels:
        app: reindex
    spec:
      containers:
      - name: reindex
        image: example.invalid/reindex:1.4.0
      restartPolicy: Never
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
