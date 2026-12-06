set -eu
mkdir -p /lab
cat > /lab/diagnostics.txt <<'KISUKE_FIXTURE'
kubectl drain: Cannot evict pod because it would violate the pod's disruption budget
ledger: currentHealthy=3 desiredHealthy=3 disruptionsAllowed=0
KISUKE_FIXTURE
cat > /lab/pdb.yaml <<'KISUKE_FIXTURE'
apiVersion: policy/v1
kind: PodDisruptionBudget
metadata:
  name: ledger
  namespace: operations
spec:
  minAvailable: 3
  selector:
    matchLabels:
      app: ledger
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
