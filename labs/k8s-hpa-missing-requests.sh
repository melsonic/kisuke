set -eu
mkdir -p /lab
cat > /lab/diagnostics.txt <<'KISUKE_FIXTURE'
Warning FailedGetResourceMetric: missing request for cpu in container gateway
KISUKE_FIXTURE
cat > /lab/deployment.yaml <<'KISUKE_FIXTURE'
apiVersion: apps/v1
kind: Deployment
metadata:
  name: gateway
  namespace: operations
spec:
  selector:
    matchLabels:
      app: gateway
  template:
    metadata:
      labels:
        app: gateway
    spec:
      containers:
      - name: gateway
        image: example.invalid/gateway:1.4.0
KISUKE_FIXTURE
cat > /lab/hpa.yaml <<'KISUKE_FIXTURE'
apiVersion: autoscaling/v2
kind: HorizontalPodAutoscaler
metadata:
  name: gateway
  namespace: operations
spec:
  scaleTargetRef:
    apiVersion: apps/v1
    kind: Deployment
    name: gateway
  minReplicas: 1
  maxReplicas: 2
  metrics:
  - type: Resource
    resource:
      name: cpu
      target:
        type: Utilization
        averageUtilization: 90
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
