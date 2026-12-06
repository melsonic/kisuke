# Kisuke

Practice Linux, DevOps, networking, Kubernetes, security, and CI/CD in local Docker labs.

## Install

Start Docker with Linux containers. Download the installer from GitHub Releases and replace `OWNER/REPO` with the repository name.

- **Linux and macOS** — `sh ./install.sh OWNER/REPO`
- **Windows** — `.\install.ps1 -Repository OWNER/REPO`

Launch Kisuke from the path the installer prints. Kisuke checks for updates on startup and prompts you to reopen when an update is ready.

## Release

Bump the version in `Cargo.toml`, run `cargo check` to refresh `Cargo.lock`, then commit and push a matching tag such as `v0.1.1`. [Release workflow](.github/workflows/release.yml)

[Font license](assets/fonts/LICENSE.TXT) · [Vercel terminal themes](https://vercel.com/geist/terminal) · [Vendored xattr licenses](vendor/xattr/)

## Challenge ratings

Each challenge shows a learning value scored on how much its checked objectives exercise transferable judgment. A 1 repeats a supplied action, 2 practices a narrow operation, 3 applies a common technique, 4 combines diagnosis with a verified repair, and 5 tests recovery, edge cases, or decisions that generalize across incidents. Difficulty describes how hard the task is to solve.

Each section also estimates independence on similar tasks after unaided completion. The five levels are following instructions, working with hints, handling familiar cases independently, adapting to routine variations, and handling unfamiliar incidents independently. These are curriculum estimates. The labs do not measure completion speed or production performance.

The 89 recovery drills require a self-contained shell script that can reproduce the solution from the original incident. After the interactive objectives pass, Kisuke starts a separate lab container, runs the script, grades the result, then runs and grades it again. The second pass checks whether the repair still works when the system is already healthy. The other 31 challenges already test recovery or edge cases directly.
