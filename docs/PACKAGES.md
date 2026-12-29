# Package distribution — NoteGhost preview

Version: **1.0.0-rc.1** (not production-ready). The Windows executable is unsigned; native Windows GUI and live-drive checks are pending. Do not disable security protections. Use authorized, copied or synthetic artifacts.

## Public downloads

[GitHub release](https://github.com/harsh-h4x/NoteGhost/releases/tag/v1.0.0-rc.1): Windows x64 GUI/CLI ZIP, Linux x64 CLI ZIP, standalone Debian amd64 CLI package, source archive and SHA-256 checksums.

| Artifact | Platform | SHA-256 |
| --- | --- | --- |
| [Windows ZIP](https://github.com/harsh-h4x/NoteGhost/releases/download/v1.0.0-rc.1/NoteGhost-1.0.0-rc.1-Windows-x64.zip) | Windows x64, unsigned GUI + CLI | `b1a1c9722fdc743b1947bcb6a32b3196f9519175b6dbff3c0acf5caf18e389fa` |
| [Linux ZIP](https://github.com/harsh-h4x/NoteGhost/releases/download/v1.0.0-rc.1/NoteGhost-1.0.0-rc.1-Linux-x64-CLI.zip) | Linux x64, CLI only | `bef376a03bb6580637f81bbcbde4dfb96c8147a4e8a229af65b581b0a24f10ae` |
| [Debian package](https://github.com/harsh-h4x/NoteGhost/releases/download/v1.0.0-rc.1/noteghost-cli_1.0.0.rc.1-1_amd64.deb) | Debian amd64, CLI only | `14267b8187755241f0b9727225c47f7cdb5f51ba7a2ae122cd44ff2f8ef66681` |
| [Source ZIP](https://github.com/harsh-h4x/NoteGhost/releases/download/v1.0.0-rc.1/NoteGhost-1.0.0-rc.1-Source.zip) | Tagged sources | `72676cac506c5846964a3db113f51ae74e69686d667326c3c22e96d22d6c251b` |

These release hashes are the published values, not code signatures. On 29 December 2026, a [native Windows hosted runner](https://github.com/harsh-h4x/NoteGhost/actions/runs/52415464317/job/162137765122) downloaded the published Windows ZIP, matched its SHA-256, extracted it into a path containing spaces, checked the bundled sample hash, ran the packaged CLI on that sample and verified three output files. The synthetic source hash was unchanged. This verifies the actual released CLI, not interactive GUI operation or a Scoop/WinGet install. Verify the chosen download before execution. The Debian package and tagged fixture were also rehashed during the independent [Linux CLI demonstration](CLI_DEMO.md).

## GitHub Packages container registry (Linux amd64 CLI)

[Public noteghost-cli package](https://github.com/users/harsh-h4x/packages/container/package/noteghost-cli) — version `1.0.0-rc.1`.

```sh
docker pull ghcr.io/harsh-h4x/noteghost-cli:1.0.0-rc.1
```

For reproducibility, the tested image digest is:
`ghcr.io/harsh-h4x/noteghost-cli@sha256:b407e245de5edd52f5913f1ed7ff6506d53a9cd7f8877e7348ccd1f78eb54859`.

On Linux or WSL with Docker, place a copied or synthetic TabState sample `demo.bin` in an existing `input/` folder. Output must be a separate writable folder; the CLI creates a new case subfolder.

```sh
mkdir -p output
docker run --rm --network none --read-only --cap-drop ALL \
  --security-opt no-new-privileges --user "$(id -u):$(id -g)" \
  --mount "type=bind,src=$PWD/input,dst=/input,readonly" \
  --mount "type=bind,src=$PWD/output,dst=/output" \
  ghcr.io/harsh-h4x/noteghost-cli:1.0.0-rc.1 tab /input/demo.bin /output/case

docker run --rm --network none --read-only --cap-drop ALL \
  --security-opt no-new-privileges --user "$(id -u):$(id -g)" \
  --mount "type=bind,src=$PWD/output,dst=/output,readonly" \
  ghcr.io/harsh-h4x/noteghost-cli:1.0.0-rc.1 verify /output/case
```

The GitHub Actions publishing run verified the original release ZIP SHA-256, built the single-architecture image, ran the offline synthetic CLI and verified its evidence bundle before publication, then successfully pushed and pulled the versioned image. The image contains the offline CLI only; no Windows GUI, no Docker socket, no privileged mode.

## Windows Scoop (project-hosted bucket)

With Scoop already installed, run:
```powershell
scoop bucket add noteghost https://github.com/harsh-h4x/NoteGhost
scoop install noteghost/noteghost
```
The bucket exposes `noteghost` and `noteghost-cli`. Its [manifest](../bucket/noteghost.json) was validated against Scoop's schema, and its digest and ZIP contents were verified. Native Windows installation and uninstallation testing are pending. This is the project's own bucket, not an entry in Scoop's default catalog.

## Debian/Kali (64-bit CLI)

Download the `.deb` from the release page and compare its SHA-256 to the published digest. GitHub replaces the tilde in its filename with a dot. Rename it to the original filename for the checksum list or use the explicit digest in the release notes. Install from the download directory:
```sh
printf '%s  %s\n' '14267b8187755241f0b9727225c47f7cdb5f51ba7a2ae122cd44ff2f8ef66681' 'noteghost-cli_1.0.0.rc.1-1_amd64.deb' | sha256sum -c && sudo apt install ./noteghost-cli_1.0.0.rc.1-1_amd64.deb
noteghost-cli
```
Requires glibc 2.34+ and libgcc-s1. Package extraction and an offline synthetic CLI smoke test passed. APT installation, an unprivileged offline synthetic CLI run, unchanged source hash, evidence-manifest verification and package purge passed in [Debian 13 disposable containers](https://github.com/harsh-h4x/NoteGhost/actions/runs/51860292794/job/160333453032). Native Kali rolling or physical Linux installation is not yet tested. This is a standalone package, not an official distribution repository entry; see the [Kali source-packaging readiness checklist](KALI_READINESS.md).

## Build from source with Rust Cargo

Stable Rust and the platform build prerequisites in the README are required. The CLI is cross-platform:
```sh
cargo install --git https://github.com/harsh-h4x/NoteGhost --tag v1.0.0-rc.1 --locked --bin noteghost-cli
```
On Windows only, add `--bin noteghost` to build the GUI as well. This command installs directly from GitHub source, not crates.io. It has not been rerun in this packaging environment; the tagged code previously built in CI.

## WinGet (manifest preview)

The [three WinGet manifests](../packaging/winget) for `HarshH4X.NoteGhost.Preview` passed the Microsoft 1.10.0 JSON schemas. The installer checksum and nested executable paths were checked against the published ZIP. The same manifests were upgraded to the 1.28.0 schema and [submitted to the Microsoft community WinGet catalog](https://github.com/microsoft/winget-pkgs/pull/517218). As checked on 27 December 2026 UTC, automated catalog validation and the Azure pipeline passed, the CLA block was lifted, and the bot enabled auto-merge. The submission remains open awaiting volunteer moderator approval (no reviews); the package is not yet in the official catalog. Test installation/uninstallation on a Windows 11 x64 VM. The local manifest feature must be enabled according to the official WinGet docs if testing locally.

## Registry status

- GitHub Releases: published and all asset hashes verified.
- GitHub Packages: public Linux amd64 CLI container published and verified.
- Scoop: project-owned manifest published, Windows install test pending.
- WinGet: official catalog submission [#517218](https://github.com/microsoft/winget-pkgs/pull/517218) passed automated validation; awaiting volunteer moderator approval; native install test pending.
- Crates.io: package source available via Git, registry publishing requires authenticated maintainer access and a successful `cargo publish --dry-run`.
- Chocolatey: not published; requires native package verification and publisher credentials.
- Arch/AUR: no verified Arch package; needs an isolated Arch build, install, test and removal before adding a manifest or submitting.
- Homebrew: no verified formula; the Linux amd64 binary does not establish macOS compatibility. A source build and target-platform tests are required before adding a formula.
- Debian/Kali archive: the standalone package passed Debian 13 tests; source packaging and Kali-specific checks remain pending.

No registry approval, code signing, or download numbers are claimed.
