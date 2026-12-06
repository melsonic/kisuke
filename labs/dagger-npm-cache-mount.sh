set -eu
mkdir -p /lab
cat > /lab/verify.ts <<'KISUKE_FIXTURE'
import { Container, Directory, dag, func, object } from "@dagger.io/dagger"

@object()
export class Checks {
  @func()
  verify(source: Directory): Container {
    return dag.container().from("node:22").withDirectory("/app", source)
      .withWorkdir("/app").withMountedCache("/tmp/packages", dag.cacheVolume("npm-cache"))
      .withExec(["npm", "ci"]).withExec(["npm", "test"])
  }
}
KISUKE_FIXTURE
cat > /lab/runner.log <<'KISUKE_FIXTURE'
npm config get cache: /root/.npm; cache volume mount observed at /tmp/packages
KISUKE_FIXTURE
touch /lab/.ready
exec sleep infinity
