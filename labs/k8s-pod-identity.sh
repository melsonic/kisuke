set -eu
mkdir -p /lab
cat > /lab/diagnostics.txt <<'KISUKE_FIXTURE'
identity audit: operations/exporter is assigned default; expected telemetry-exporter; API token automount is disabled
KISUKE_FIXTURE
cat > /lab/pod.yaml <<'KISUKE_FIXTURE'
apiVersion: v1
kind: Pod
metadata:
  name: exporter
  namespace: operations
spec:
  serviceAccountName: default
  automountServiceAccountToken: false
  containers:
  - name: exporter
    image: example.invalid/exporter:1.4.0
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
