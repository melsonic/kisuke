set -eu
mkdir -p /lab
cat > /lab/diagnostics.txt <<'KISUKE_FIXTURE'
conversion: repeated conversion failures consumed the batch worker for over 30 minutes
KISUKE_FIXTURE
cat > /lab/job.yaml <<'KISUKE_FIXTURE'
apiVersion: batch/v1
kind: Job
metadata:
  name: conversion
  namespace: operations
spec:
  backoffLimit: 12
  activeDeadlineSeconds: 2400
  template:
    metadata:
      labels:
        app: conversion
    spec:
      containers:
      - name: conversion
        image: example.invalid/conversion:1.4.0
      restartPolicy: Never
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
