set -eu
mkdir -p /lab
cat > /lab/diagnostics.txt <<'KISUKE_FIXTURE'
ledger-0 cannot resolve ledger-1.ledger-peers.operations.svc; expected one DNS name per peer
KISUKE_FIXTURE
cat > /lab/service.yaml <<'KISUKE_FIXTURE'
apiVersion: v1
kind: Service
metadata:
  name: ledger-peers
  namespace: operations
spec:
  selector:
    app: ledger
  ports:
  - port: 7000
KISUKE_FIXTURE
cat > /lab/statefulset.yaml <<'KISUKE_FIXTURE'
apiVersion: apps/v1
kind: StatefulSet
metadata:
  name: ledger
  namespace: operations
spec:
  selector:
    matchLabels:
      app: ledger
  template:
    metadata:
      labels:
        app: ledger
    spec:
      containers:
      - name: ledger
        image: example.invalid/ledger:1.4.0
  serviceName: ledger-old
  replicas: 3
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
