set -eu
mkdir -p /lab
mkdir -p /lab/tools
cat > /lab/tools/dagger <<'KISUKE_FIXTURE'
#!/bin/sh
printf '%s\n' "$0" "$@"
KISUKE_FIXTURE
chmod +x /lab/tools/dagger
cat > /lab/run-audit <<'KISUKE_FIXTURE'
#!/bin/sh
dagger api call checks audit --token="$TEST_TOKEN"
KISUKE_FIXTURE
chmod +x /lab/run-audit
cat > /lab/audit.ts <<'KISUKE_FIXTURE'
import { Container, dag, func, object } from "@dagger.io/dagger"

@object()
export class Checks {
  @func()
  audit(token: string): Container {
    return dag.container().from("alpine:3.22").withEnvVariable("TEST_TOKEN", token)
      .withExec(["sh", "-ec", 'test -n "$TEST_TOKEN"'])
  }
}
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
