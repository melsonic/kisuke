set -eu
mkdir -p /lab
cat > /lab/deployment.yaml <<'YAML'
apiVersion: apps/v1
kind: Deployment
metadata:
  name: catalog
spec:
  selector:
    matchLabels:
      app: catalog
  template:
    metadata:
      labels:
        app: catalog
    spec:
      containers:
        - name: catalog
          image: example.invalid/catalog:1.2.0
          ports:
            - name: http
              containerPort: 8080
YAML
cat > /lab/service.yaml <<'YAML'
apiVersion: v1
kind: Service
metadata:
  name: catalog
spec:
  selector:
    app: catalogs
  ports:
    - name: http
      port: 80
      targetPort: 8000
YAML
touch /lab/.ready
exec sleep infinity
