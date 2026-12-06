set -eu
mkdir -p /lab
cat > /lab/deployment.yaml <<'YAML'
apiVersion: apps/v1
kind: Deployment
metadata:
  name: orders
spec:
  replicas: 3
  selector:
    matchLabels:
      app: orders
  strategy:
    type: RollingUpdate
    rollingUpdate:
      maxSurge: 0
      maxUnavailable: 1
  template:
    metadata:
      labels:
        app: orders
    spec:
      containers:
        - name: api
          image: example.invalid/orders:1.6.0
          ports:
            - name: http
              containerPort: 8080
          readinessProbe:
            httpGet:
              path: /healthz
              port: 8000
            failureThreshold: 1
          resources:
            requests:
              cpu: 50m
              memory: 64Mi
            limits:
              cpu: 100m
              memory: 128Mi
        - name: metrics
          image: example.invalid/orders-metrics:1.1.0
          resources:
            requests:
              cpu: 25m
              memory: 32Mi
YAML
touch /lab/.ready
exec sleep infinity
