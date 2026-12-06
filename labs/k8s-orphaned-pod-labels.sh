set -eu
mkdir -p /lab
cat > /lab/diagnostics.txt <<'KISUKE_FIXTURE'
Deployment ingest: spec.template.metadata.labels: Invalid value: selector does not match template labels
KISUKE_FIXTURE
cat > /lab/deployment.yaml <<'KISUKE_FIXTURE'
apiVersion: apps/v1
kind: Deployment
metadata:
  name: ingest
  namespace: operations
spec:
  selector:
    matchLabels:
      app: ingest
  template:
    metadata:
      labels:
        app: ingests
        team: analytics
    spec:
      containers:
      - name: ingest
        image: example.invalid/ingest:1.4.0
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
