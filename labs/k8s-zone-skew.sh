set -eu
mkdir -p /lab
cat > /lab/diagnostics.txt <<'KISUKE_FIXTURE'
incident snapshot: operations/stream has 4 replicas in zone-a and 0 in zone-b; losing zone-a took all replicas offline
KISUKE_FIXTURE
cat > /lab/deployment.yaml <<'KISUKE_FIXTURE'
apiVersion: apps/v1
kind: Deployment
metadata:
  name: stream
  namespace: operations
spec:
  selector:
    matchLabels:
      app: stream
  template:
    metadata:
      labels:
        app: stream
    spec:
      containers:
      - name: stream
        image: example.invalid/stream:1.4.0
  replicas: 4
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
