set -eu
mkdir -p /lab
cat > /lab/diagnostics.txt <<'KISUKE_FIXTURE'
Warning FailedMount: persistentvolumeclaim writer-cache not found
PVC operations/writer-data Bound
KISUKE_FIXTURE
cat > /lab/pod.yaml <<'KISUKE_FIXTURE'
apiVersion: v1
kind: Pod
metadata:
  name: writer
  namespace: operations
spec:
  volumes:
  - name: data
    persistentVolumeClaim:
      claimName: writer-cache
  containers:
  - name: writer
    image: example.invalid/writer:1.4.0
    volumeMounts:
    - name: data
      mountPath: /var/lib/writer
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
