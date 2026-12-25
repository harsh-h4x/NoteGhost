# Package distribution — NoteGhost preview

Version: **1.0.0-rc.1** (not production-ready). The Windows executable is unsigned; native Windows GUI and live-drive checks are pending. Do not disable security protections. Use authorized, copied or synthetic artifacts.

## Public downloads

[GitHub release](https://github.com/harsh-h4x/NoteGhost/releases/tag/v1.0.0-rc.1): Windows x64 GUI/CLI ZIP, Linux x64 CLI ZIP, Debian/Kali amd64 CLI package, source archive and SHA-256 checksums.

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
sudo apt install ./noteghost-cli_1.0.0.rc.1-1_amd64.deb
noteghost-cli
```
Requires glibc 2.34+ and libgcc-s1. Package extraction and an offline synthetic CLI smoke test passed; native apt installation/removal on Kali or Debian remain untested. This is a standalone package, not an official distribution repository entry.

## Build from source with Rust Cargo

Stable Rust and the platform build prerequisites in the README are required. The CLI is cross-platform:
```sh
cargo install --git https://github.com/harsh-h4x/NoteGhost --tag v1.0.0-rc.1 --locked --bin noteghost-cli
```
On Windows only, add `--bin noteghost` to build the GUI as well. This command installs directly from GitHub source, not crates.io. It has not been rerun in this packaging environment; the tagged code previously built in CI.

## WinGet (manifest preview)

The [three WinGet manifests](../packaging/winget) for `HarshH4X.NoteGhost.Preview` passed the Microsoft 1.10.0 JSON schemas. The installer checksum and nested executable paths were checked against the published ZIP. The same manifests were upgraded to the 1.28.0 schema and [submitted to the Microsoft community WinGet catalog](https://github.com/microsoft/winget-pkgs/pull/517218). Review and validation are pending. Test installation/uninstallation on a Windows 11 x64 VM. The local manifest feature must be enabled according to the official WinGet docs if testing locally.

## Registry status

- GitHub Releases: published and all asset hashes verified.
- Scoop: project-owned manifest published, Windows install test pending.
- WinGet: official catalog submission [#517218](https://github.com/microsoft/winget-pkgs/pull/517218) awaiting review, validation and CLA status; native install test pending.
- Crates.io: package source available via Git, registry publishing requires authenticated maintainer access and a successful `cargo publish --dry-run`.
- Chocolatey: not published; requires native package verification and publisher credentials.

No registry approval, code signing, or download numbers are claimed.
