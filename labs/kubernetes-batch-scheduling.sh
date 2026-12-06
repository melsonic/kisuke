set -eu
mkdir -p /lab
cat > /lab/job.yaml <<'YAML'
apiVersion: batch/v1
kind: Job
metadata:
  name: statement-export
  namespace: billing
spec:
  template:
    spec:
      restartPolicy: Never
      nodeSelector:
        storage: archive
      containers:
        - name: exporter
          image: example.invalid/statement-export:2.2.0
          resources:
            requests:
              cpu: 250m
              memory: 128Mi
YAML
cat > /lab/scheduler-events.txt <<'EVENTS'
Warning  FailedScheduling  default-scheduler  0/3 nodes are available: 3 node(s) didn't match Pod's node affinity/selector.
EVENTS
cat > /lab/node-inventory.txt <<'NODES'
NAME          LABELS           TAINTS
general-01    storage=general  <none>
general-02    storage=general  <none>
export-01     storage=fast     dedicated=batch:NoSchedule
NODES
touch /lab/.ready
exec sleep infinity
