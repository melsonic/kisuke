set -eu
mkdir -p /lab
cat > /lab/pod.yaml <<'YAML'
apiVersion: v1
kind: Pod
metadata:
  name: dispatch-worker
  namespace: fulfillment
spec:
  containers:
    - name: worker
      image: example.invalid/dispatch-worker:1.4.2
      env:
        - name: WORK_QUEUE
          valueFrom:
            configMapKeyRef:
              name: worker-runtime
              key: QUEUE
YAML
cat > /lab/configmap.yaml <<'YAML'
apiVersion: v1
kind: ConfigMap
metadata:
  name: worker-runtime
  namespace: fulfillment
data:
  QUEUE_NAME: dispatch-v2
  LOG_LEVEL: info
YAML
cat > /lab/pod-events.txt <<'EVENTS'
NAMESPACE     NAME              TYPE      REASON   MESSAGE
fulfillment  dispatch-worker   Warning   Failed   Error: couldn't find key QUEUE in ConfigMap fulfillment/worker-runtime
EVENTS
touch /lab/.ready
exec sleep infinity
