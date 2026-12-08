# Kisuke

Practice Linux, DevOps, networking, Kubernetes, security, and CI/CD in local Docker labs.

## Install

Start Docker with Linux containers. Choose a download from GitHub Releases.

- **Windows x64 installer** — Run `devlab-windows-x86_64-setup.exe`, then open **Kisuke** from the Start menu. Setup installs for the current user and adds Kisuke to Windows Installed Apps.
- **Windows x64 portable** — Double-click `devlab-windows-x86_64.exe` directly from any writable folder. Windows saves progress and preferences in the same user profile as the installed app.
- **Linux and macOS** — Run the standalone binary for your platform or run `sh ./install.sh OWNER/REPO` and launch Kisuke from the path the script prints. Replace `OWNER/REPO` with the repository name.
- **Linux x86-64 with CPU rendering** — Extract `devlab-linux-x86_64-software-rendering.tar.xz` and run `./kisuke` from the extracted folder. This download includes Mesa Lavapipe for systems without a working Vulkan driver. It requires a Linux desktop session and glibc 2.35 or newer.

Both Windows downloads open Kisuke without a console window. The PowerShell installer (`.\install.ps1 -Repository OWNER/REPO`) is also available for scripted installs. Kisuke checks for updates on startup and prompts you to reopen when an update is ready.

Use **−** and **+** in the header to zoom the interface and terminal. Click the percentage to reset to 100%. The keyboard shortcuts are `Ctrl` + `=`, `-`, or `0` on Windows and Linux, and `⌘` + `=`, `-`, or `0` on macOS.

## Release

Bump the version in `Cargo.toml`, run `cargo check` to refresh `Cargo.lock`, then commit and push a matching tag such as `v0.1.1`. [Release workflow](.github/workflows/release.yml)

[Font license](assets/fonts/LICENSE.TXT) · [Vercel terminal themes](https://vercel.com/geist/terminal) · [Vendored xattr licenses](vendor/xattr/)

## Lab ratings

Each lab shows a learning value scored on how much its checked objectives exercise transferable judgment. A 1 repeats a supplied action, 2 practices a narrow operation, 3 applies a common technique, 4 combines diagnosis with a verified repair, and 5 tests recovery, edge cases, or decisions that generalize across incidents. Difficulty describes how hard the task is to solve.

Each section also estimates independence on similar tasks after unaided completion. The five levels are following instructions, working with hints, handling familiar cases independently, adapting to routine variations, and handling unfamiliar incidents independently. These are curriculum estimates. The labs do not measure completion speed or production performance.

The 89 recovery drills require a self-contained shell script that can reproduce the solution from the original incident. After the interactive objectives pass, Kisuke starts a separate lab container, runs the script, grades the result, then runs and grades it again. The second pass checks whether the repair still works when the system is already healthy. The other 31 labs already test recovery or edge cases directly.
