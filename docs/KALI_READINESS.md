# Debian and Kali source-packaging readiness

**Status: preparation only.** NoteGhost's standalone Debian amd64 release candidate is not a Kali Linux or Debian archive package, and no upstream submission or adoption is claimed. This checklist focuses solely on the authorized, offline command-line application; the Windows graphical program is not in scope. No live drives, real user artifacts, private records or unapproved scans are needed for validation.

## Published binary evidence

| Field | Verified description |
| --- | --- |
| Upstream source | [harsh-h4x/NoteGhost](https://github.com/harsh-h4x/NoteGhost) |
| Tagged release | [v1.0.0-rc.1](https://github.com/harsh-h4x/NoteGhost/releases/tag/v1.0.0-rc.1), commit `148db37f0d21fcfcab665f1107ce207bc86deb1e` |
| License | MIT; review transitive dependencies before archive submission |
| Binary package | `noteghost-cli`, version `1.0.0~rc.1-1`, amd64 |
| Runtime dependencies declared | `libc6 (>= 2.34)` and `libgcc-s1` |
| Released binary asset filename | `noteghost-cli_1.0.0.rc.1-1_amd64.deb` |
| Released asset SHA-256 | `14267b8187755241f0b9727225c47f7cdb5f51ba7a2ae122cd44ff2f8ef66681` |
| Synthetic fixture | `examples/demo.bin` from exact tagged source; SHA-256 `7948a9d2548fd6c61983c195e3ea0981c259ee98775584e5fb728744d64692e3` |

The published binary and its digest were independently downloaded and reconciled with the published release checksum manifest. GitHub has changed the tilde in the asset filename to a dot, while the package's internal Debian version retains the tilde. The new [published Debian package smoke workflow](https://github.com/harsh-h4x/NoteGhost/actions/workflows/debian-package-smoke.yml) verifies the exact asset and fixture by pinned checksums before attempting installation. It installs with APT in a disposable Debian 13 image, runs the bundled public synthetic fixture with networking disabled and a non-root UID, verifies the unsigned evidence manifest and unchanged input checksum, then purges the package in a second disposable container derived from the same installed image. No host package-manager changes are made.

**Verified in CI:** [Debian package smoke run #51860292794](https://github.com/harsh-h4x/NoteGhost/actions/runs/51860292794/job/160333453032) completed successfully. The logs show both checksums matched, apt installed the exact internal Debian version, the unprivileged offline synthetic CLI run verified the case and unchanged input, and package purge plus executable removal passed. A Debian container run demonstrates Debian userland behavior only; it is not a Kali rolling, Windows, physical-storage, evidence-authenticity or official archive validation.

## Why a source package is required

Kali's [Submitting tools](https://www.kali.org/docs/tools/submitting-tools/) and [packaging example](https://www.kali.org/docs/development/intro-to-packaging-example/) explain the expected packaging process. Kali's [2023.3 release notes](https://www.kali.org/blog/kali-linux-2023-3-release/) explicitly distinguish source builds from submission of prebuilt Debian files. A working standalone `.deb` is useful evidence, but it is **not** the qualifying source packaging itself.

The current tagged NoteGhost source does not supply a complete `debian/` package definition. Before any archive request, a prospective maintainer should prepare and review:

| Source packaging deliverable | Readiness |
| --- | --- |
| Tagged upstream source tarball that matches the release; verify original contents and reproducible retrieval | Tag exists; source archive preparation and review for archive standards pending |
| `debian/control`: source stanza, accurate binary CLI package stanza, suitable maintainer contact, build dependencies and supported architectures | Pending |
| `debian/changelog`: conventional release version, distribution and maintainer sign-off | Pending |
| `debian/copyright`: upstream and dependency license review, machine-readable notices and packaging license | Pending |
| `debian/rules`: build from source using Debian packaging helpers rather than importing the upstream binary; select CLI only | Pending |
| Appropriate `debian/source/format`, watch file or documented upstream release retrieval, and any justified patches | Pending |
| Confirm Cargo.lock dependency versions against Debian/Kali packaged Rust crates; resolve dependencies through distro-supported sources without fetching arbitrary crates during builds; document legitimate packaging-only patches and licenses | Pending |
| Build a source package and binary package in isolated Kali development build environment (e.g., documented sbuild workflow); check build without network where required | Pending |
| Run lintian, review emitted findings rather than suppressing them, and validate file locations, dependencies, copyright and changelog | Pending |
| Include autopkgtest using only known synthetic fixtures; perform native archive package install, offline functional test and removal with non-root normal use | Pending |
| Review actual supported architecture variants instead of labeling the existing amd64 build as multiarch | Pending |
| Maintainer review of release process, update ownership, issue response, and security disclosure policy | Pending |

Primary references: [Debian Policy — source packages](https://www.debian.org/doc/debian-policy/ch-source.html), [control fields](https://www.debian.org/doc/debian-policy/ch-controlfields), [documentation and copyright](https://www.debian.org/doc/debian-policy/ch-docs), [Kali packaging system setup](https://www.kali.org/docs/development/setting-up-packaging-system/), and [Kali relationship with Debian](https://www.kali.org/docs/policy/kali-linux-relationship-with-debian/).

## Initial Debian 13 dependency inventory

Read against the exact [tagged Cargo manifest](https://github.com/harsh-h4x/NoteGhost/blob/v1.0.0-rc.1/Cargo.toml) and [lockfile](https://github.com/harsh-h4x/NoteGhost/blob/v1.0.0-rc.1/Cargo.lock), then checked against official Debian Trixie package records on 27 December 2026 UTC. This is a starting inventory, not an installable dependency resolution.

| Direct cross-platform Rust crate | Upstream locked version | Debian Trixie listed upstream version | Debian candidate crate package |
| --- | --- | --- | --- |
| crc32fast | 1.5.6 | 1.4.2 | [librust-crc32fast-dev](https://packages.debian.org/trixie/librust-crc32fast-dev) |
| encoding_rs | 0.8.44 | 0.8.35 | [librust-encoding-rs-dev](https://packages.debian.org/source/stable/rust-encoding-rs) |
| chrono | 0.4.46 | 0.4.39 | [librust-chrono-dev](https://packages.debian.org/trixie/librust-chrono-dev) |
| sha2 | 0.10.9 | 0.10.8 | [librust-sha2-dev](https://packages.debian.org/trixie/librust-sha2-dev) |
| similar | 2.7.0 | 2.7.0 | [librust-similar-dev](https://packages.debian.org/source/stable/rust-similar) |
| memchr | 2.8.4 | 2.7.4 | [librust-memchr-dev](https://packages.debian.org/trixie/librust-memchr-dev) |

Five of the six direct versions differ from the tag's lockfile. Their versions meet the declared version ranges on paper, but compatibility with the code and the complete dependency graph is unproven. Do not remove the upstream lockfile or loosen constraints without a reviewed packaging-only dependency policy and repeatable tests. The Windows-only direct dependencies (`windows-sys`, `eframe`, `rfd`) may still influence dependency resolution even for a Linux CLI-only build; review the relevant distro packaging patches rather than assuming they disappear from Cargo's resolution.

Kali Rolling is not Trixie. Repeat the inventory in a clean Kali package builder using its actual package index, including transitive crates, feature-specific packages, and licenses. A packaging build must resolve its dependencies using the archive-supported sources, build from the source tarball, and pass offline synthetic tests. The current environment could read Debian records and rehash the exact binary and fixture, but had no usable Cargo, rustc, sbuild, or lintian and no local package index for the candidate Rust crates. No source rebuild or Kali test was performed; these findings do not replace the pending work above.

## Scope and overlapping software

The narrow candidate use case is analysis of an authorized, copied Windows Notepad artifact on Linux, with local evidence-review output and explicit uncertainty labels. [The Sleuth Kit](https://www.kali.org/tools/sleuthkit/) and [Autopsy](https://www.kali.org/tools/autopsy/) already provide broader file-system forensic capabilities. They are not interchangeable with this particular application-specific parser, but there is overlap in evidence-review workflows. A submission should explain the narrow gap using synthetic examples and avoid claiming unique capabilities, a general replacement, or guaranteed recovery. See [Kali's tools policy](https://www.kali.org/docs/policy/penetration-testing-tools-policy/).

## Submission boundary

The official [Kali instructions](https://www.kali.org/docs/tools/submitting-tools/) specify what maintainers need to consider a new tool. A future request should include the verified tool name, upstream source and release version, license, build/runtime dependencies, description of the narrow defensive value, comparable software, maintenance status, installation and synthetic validation evidence, and the actual reviewed source packaging. Do not submit a binary-only request or imply endorsement.

No request has been filed. An archive listing, approval and candidate maintenance arrangements are independent decisions of the distribution team. The official tracker and tool catalogue remain authoritative. Before filing, complete the source work and review the current official requirements again.
