set -eu
mkdir -p /lab
cat > /lab/diagnostics.txt <<'KISUKE_FIXTURE'
collector: cannot open /etc/collector/settings.ini: no such file or directory
KISUKE_FIXTURE
cat > /lab/pod.yaml <<'KISUKE_FIXTURE'
apiVersion: v1
kind: Pod
metadata:
  name: collector
  namespace: operations
spec:
  volumes:
  - name: runtime-config
    configMap:
      name: collector-settings
  containers:
  - name: collector
    image: example.invalid/collector:1.4.0
    volumeMounts:
    - name: runtime-config
      mountPath: /etc/defaults
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
