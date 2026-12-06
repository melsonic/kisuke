set -eu
mkdir -p /lab
cat > /lab/diagnostics.txt <<'KISUKE_FIXTURE'
worker: create /tmp/work.json: read-only file system
KISUKE_FIXTURE
cat > /lab/pod.yaml <<'KISUKE_FIXTURE'
apiVersion: v1
kind: Pod
metadata:
  name: worker
  namespace: operations
spec:
  securityContext:
    runAsNonRoot: true
    runAsUser: 10001
    seccompProfile:
      type: RuntimeDefault
  containers:
  - name: worker
    image: example.invalid/worker:1.4.0
    securityContext:
      allowPrivilegeEscalation: false
      readOnlyRootFilesystem: true
      capabilities:
        drop:
        - ALL
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
