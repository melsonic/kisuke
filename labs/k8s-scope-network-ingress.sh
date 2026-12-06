set -eu
mkdir -p /lab
cat > /lab/diagnostics.txt <<'KISUKE_FIXTURE'
traffic audit: both edge/router and edge/worker successfully reached operations/invoice:8080; only the router should be allowed
KISUKE_FIXTURE
cat > /lab/policy.yaml <<'KISUKE_FIXTURE'
apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata:
  name: invoice
  namespace: operations
spec:
  podSelector:
    matchLabels:
      app: invoice
  policyTypes:
  - Ingress
  ingress:
  - from:
    - namespaceSelector:
        matchLabels:
          tenant: edge
    ports:
    - protocol: TCP
      port: 8080
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
