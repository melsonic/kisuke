set -eu
mkdir -p /lab
cat > /lab/diagnostics.txt <<'KISUKE_FIXTURE'
DaemonSet node-agent: DESIRED 0 CURRENT 0
workers-1 kubernetes.io/os=linux pool=workers
workers-2 kubernetes.io/os=linux pool=workers
windows-1 kubernetes.io/os=windows pool=other
KISUKE_FIXTURE
cat > /lab/daemonset.yaml <<'KISUKE_FIXTURE'
apiVersion: apps/v1
kind: DaemonSet
metadata:
  name: node-agent
  namespace: operations
spec:
  selector:
    matchLabels:
      app: node-agent
  template:
    metadata:
      labels:
        app: node-agent
    spec:
      containers:
      - name: node-agent
        image: example.invalid/node-agent:1.4.0
      nodeSelector:
        kubernetes.io/os: darwin
        pool: workers
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
