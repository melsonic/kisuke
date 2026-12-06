set -eu
mkdir -p /lab
cat > /lab/role.yaml <<'YAML'
apiVersion: rbac.authorization.k8s.io/v1
kind: Role
metadata:
  name: rollout-agent
  namespace: storefront
rules:
  - apiGroups: ["apps"]
    resources: ["deployments"]
    verbs: ["get", "list", "patch"]
  - apiGroups: [""]
    resources: ["configmaps"]
    verbs: ["get"]
YAML
cat > /lab/binding.yaml <<'YAML'
apiVersion: rbac.authorization.k8s.io/v1
kind: RoleBinding
metadata:
  name: rollout-agent
  namespace: storefront
subjects:
  - kind: ServiceAccount
    name: rollout-preview
    namespace: storefront
roleRef:
  apiGroup: rbac.authorization.k8s.io
  kind: Role
  name: rollout-agent
YAML
cat > /lab/release-log.txt <<'LOG'
rollout-agent: GET apps/v1 Deployment storefront/checkout-api
Error from server (Forbidden): deployments.apps "checkout-api" is forbidden: User "system:serviceaccount:storefront:release-bot" cannot get resource "deployments" in API group "apps" in the namespace "storefront"
LOG
touch /lab/.ready
exec sleep infinity
