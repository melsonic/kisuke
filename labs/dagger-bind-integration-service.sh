set -eu
mkdir -p /lab
cat > /lab/integration.ts <<'KISUKE_FIXTURE'
import { Container, Directory, Service, dag, func, object } from "@dagger.io/dagger"

@object()
export class Checks {
  @func()
  integration(source: Directory, store: Service): Container {
    return dag.container().from("alpine:3.22").withDirectory("/app", source)
      .withWorkdir("/app").withEnvVariable("STORE_ADDR", "127.0.0.1:6380")
      .withExec(["./test-integration"])
  }
}
KISUKE_FIXTURE
cat > /lab/trace.log <<'KISUKE_FIXTURE'
connect 127.0.0.1:6380: connection refused; service dependency store unused
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
