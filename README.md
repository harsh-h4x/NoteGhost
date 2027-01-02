<div align="center">
  <img src="assets/noteghost-mark.svg" width="104" alt="NoteGhost mark">
  <h1>NoteGhost</h1>
  <p><strong>Windows Notepad artifact recovery</strong></p>
  <p>Inspect retained Notepad artifacts and export verifiable evidence from authorized local copies.</p>
  <p><a href="https://github.com/harsh-h4x/NoteGhost/releases/tag/v1.0.0-rc.1"><strong>Download preview</strong></a> · <a href="docs/PACKAGES.md">Packages</a> · <a href="docs/USER_GUIDE.md">User guide</a> · <a href="docs/VALIDATION.md">Validation</a> · <a href="https://github.com/harsh-h4x/NoteGhost/labels/good%20first%20issue">Help build it</a></p>
  <p>Windows 11 x64 GUI · Offline cross-platform CLI · MIT License · 1.0.0-rc.1</p>
</div>

> **Release candidate.** This project recovers surviving artifacts; it does not guarantee undelete. The Windows executable is unsigned. See the validation matrix for what has and has not been tested.

## Development builds

Use `NoteGhost.exe --basic` for single-tab export through native Windows dialogs. The optional [offline review companion](tools/README.md) supports persistent cases, bookmarks, annotations, local timelines, CSV/JSON/HTML reports, detached signatures and raw partition extraction. Python 3.10+ is required for these companion tools. The full viewer still needs OpenGL. Desktop validation remains pending.

The source branch adds `noteghost-cli batch <copied-tab-folder> <new-output-directory>` and CLI verification of Windows GUI bulk exports. The published 1.0.0-rc.1 archives predate these changes. See the [user guide](docs/USER_GUIDE.md) for report changes, verification scope and partial results.

## CLI demonstration

<div align="center">
  <img src="assets/NoteGhost-CLI-demo.gif" width="840" alt="Real NoteGhost Linux CLI run on a bundled synthetic sample: evidence export, unchanged source and SHA-256 manifest verification">
</div>

[Download the MP4 demonstration](assets/NoteGhost-CLI-demo.mp4) · [Read the technical launch article](docs/RELEASE_ARTICLE.md) · [Join the launch discussion](https://github.com/harsh-h4x/NoteGhost/discussions/5).

Recorded from the released Linux CLI using a public synthetic sample. This verifies the export rather than the Windows GUI, live-drive recovery or evidence authenticity.

**CLI screenshot:** [open the full terminal replay](assets/demo/terminal.png) · [short GIF](assets/demo/terminal.gif) · [captured transcript and reproduction details](docs/CLI_DEMO.md). A fresh run of the verified Debian release binary on Linux confirms the bundled test source stayed unchanged and three exported files matched the unsigned manifest.


## Choose your installation

| Platform | Get started |
| --- | --- |
| Windows 11 x64 | [Download GUI and CLI preview](https://github.com/harsh-h4x/NoteGhost/releases/tag/v1.0.0-rc.1) or use the project-hosted Scoop bucket |
| Linux / WSL amd64 | [Direct CLI download](https://github.com/harsh-h4x/NoteGhost/releases/tag/v1.0.0-rc.1), Debian/Kali package, or [public GHCR CLI container](https://github.com/users/harsh-h4x/packages/container/package/noteghost-cli) |
| Developers | [Build from source](#build-and-test) or see [all packaging options](docs/PACKAGES.md) |

`docker pull ghcr.io/harsh-h4x/noteghost-cli:1.0.0-rc.1` (Linux amd64 CLI only). Microsoft WinGet [PR #517218](https://github.com/microsoft/winget-pkgs/pull/517218) passed automated package validation; final moderator approval is still pending.

## First trial: synthetic evidence only (Linux / WSL amd64)

You can evaluate the released offline CLI without admin access, a Windows machine, or your own notes. In an empty working folder, save the [published Debian CLI package](https://github.com/harsh-h4x/NoteGhost/releases/download/v1.0.0-rc.1/noteghost-cli_1.0.0.rc.1-1_amd64.deb) and the [exact tagged synthetic fixture](https://raw.githubusercontent.com/harsh-h4x/NoteGhost/148db37f0d21fcfcab665f1107ce207bc86deb1e/examples/demo.bin) as `demo.bin`. On Debian/WSL with `dpkg-deb` and `sha256sum`, use:

```sh
printf '%s  %s\n' \
  '14267b8187755241f0b9727225c47f7cdb5f51ba7a2ae122cd44ff2f8ef66681' 'noteghost-cli_1.0.0.rc.1-1_amd64.deb' \
  '7948a9d2548fd6c61983c195e3ea0981c259ee98775584e5fb728744d64692e3' 'demo.bin' \
  | sha256sum -c && \
  dpkg-deb -x noteghost-cli_1.0.0.rc.1-1_amd64.deb extracted && \
  ./extracted/usr/bin/noteghost-cli tab demo.bin trial-case && \
  ./extracted/usr/bin/noteghost-cli verify trial-case && \
  grep '^source_integrity' trial-case/run.tsv
```

Expected: one text result, three verified export files and `source_integrity` marked `unchanged` ([recorded release run](docs/CLI_DEMO.md)). A new output directory is required each time. This extracts rather than installs the package and exercises only the bundled fixture, not live recovery or the Windows GUI.

**Independent feedback welcome:** tell us whether this exact trial worked, your OS/architecture, and where the instructions were unclear in the [existing launch discussion](https://github.com/harsh-h4x/NoteGhost/discussions/5). Please report only synthetic results and never share private notes or client evidence.

## Why NoteGhost?

Windows Notepad can preserve tab text and edit records after a session closes. Related evidence can also survive in existing text files, the Recycle Bin, shadow copies, or unused NTFS records. NoteGhost brings those sources into a focused preview-and-export workflow, preserving uncertainty instead of inventing missing content.

It is built for the owner of a device, authorized digital-forensics practitioners and researchers working on copied artifacts. It does not run in the background, upload notes, bypass access controls, or alter recovered sources. There is no permanent-delete action.

| Capability | What you can inspect |
| --- | --- |
| Notepad TabState | Retained saved/unsaved tabs, before-edit states and partial records |
| File history | Existing `.txt` files, Recycle Bin and existing VSS snapshots where readable |
| Experimental NTFS | Deleted-file metadata, resident bytes, candidate free clusters and optional keyword fragments |
| Evidence review | Full available text, decoded Unicode, comparison, search, grouping, source details |
| Exports | New copies and TSV reports; offline CLI bundles with source and output SHA-256 hashes |

## Quick start (Windows)

The GUI requires a desktop graphics driver supporting OpenGL 2.0 or newer. Use a supported driver and normal Windows 11 desktop session; the hosted Windows Server runner lacks the required OpenGL support and the verified published GUI exits before opening its window there ([validation details](docs/VALIDATION.md)). Windows 11 interactive operation remains to be checked. The CLI package is unaffected by this graphics requirement.

1. Extract a release archive. If possible use another physical drive when data is missing on the source disk. Verify its SHA-256 using PowerShell `Get-FileHash <file> -Algorithm SHA256` against the release checksums.
2. Open `NoteGhost.exe` and click **Start Scan**. Choose a result to preview available text. The default scope uses your current profile and its relevant recovery sources. **Scan all fixed drives** opts into a wider search.
3. Recover to a new file or check rows and choose **Recover selected**. Report exports are local; keep private note data private.
4. For a raw NTFS partition image, use **Deep Scan → Choose image**. Live disk access is experimental, usually requires administrator permission, and can change while scanning. Avoid further writes to a disk containing important deleted evidence.

No driver, background service, cloud account, or internet access is needed by the recovery workflow. If SmartScreen warns about the unsigned executable, verify the source or build yourself; do not disable OS protections.

## Install from a package (preview)

[Download NoteGhost 1.0.0-rc.1](https://github.com/harsh-h4x/NoteGhost/releases/tag/v1.0.0-rc.1) for Windows x64, Linux x64 and Debian/Kali amd64 (CLI).

With Scoop already installed on Windows:
```powershell
scoop bucket add noteghost https://github.com/harsh-h4x/NoteGhost
scoop install noteghost/noteghost
```

This is our project-hosted Scoop bucket. The manifest has been schema-validated and the published hashes checked; native Windows package installation has not been tested. WinGet manifests have passed automated validation and await moderator approval; they are not yet listed in the official catalog. For Debian, Cargo installation from the tagged source and other distribution details, see [package distribution](docs/PACKAGES.md).

## Repeatable command-line investigations

The companion `NoteGhost-CLI.exe` (Windows) or `noteghost-cli` (Linux) accepts only regular local files. It creates a **new** evidence directory; no overwrite. On Windows PowerShell, for the bundled synthetic sample:

```powershell
.\NoteGhost-CLI.exe tab .\examples\demo.bin .\case-demo
.\NoteGhost-CLI.exe verify .\case-demo
```

For the bundled disposable NTFS partition image, unpack `tests/staged.img.gz` with your preferred decompressor, or run `python -c "import gzip,shutil; shutil.copyfileobj(gzip.open('tests/staged.img.gz','rb'),open('staged.img','wb'))"` in a fresh test folder. Do not mount the image. Then:

```powershell
.\NoteGhost-CLI.exe image .\staged.img .\case-ntfs --phrase Marker-987
.\NoteGhost-CLI.exe verify .\case-ntfs
```

The same commands work with `./noteghost-cli` on Linux. The older v0.1 `NoteGhost.exe <file> --out` interface has moved to the separate CLI executable and the `tab` subcommand. The report contains `run.tsv`, `findings.tsv`, available `result-*.txt` files and `SHA256SUMS.txt`, written last. A missing manifest indicates an incomplete export. Verification detects changes relative to the unsigned manifest, not authenticity, custody or completeness. The CLI checks input SHA-256 before and after analysis; use a frozen copy for best reliability.

### Understand the evidence labels

- **Retained tab / Before edit:** decoded surviving session data, not necessarily the text at deletion.
- **Partial:** a record ended or failed validation; missing content is not reconstructed.
- **Resident bytes:** bytes were found within an unused file record.
- **Candidate:** currently free clusters match a surviving record; association/content may be stale or overwritten.
- **Metadata only:** filename or other evidence survives but trustworthy readable text does not.
- **Fragment:** bounded reconstruction around a keyword; origin and completeness are unknown.

A `.txt` file may come from any editor. An empty search result does not prove a note never existed. Overwritten or SSD-discarded bytes cannot be reliably recovered. See the [limitations and detailed guide](docs/USER_GUIDE.md).

## Build and test

Stable Rust and platform development tools are required. On Windows use the MSVC C++ build tools; on Linux the CLI/recovery tests work without a GUI.

```sh
cargo build --release --locked --bins
cargo fmt --check
# Unpack the synthetic fixture before running tests:
python -c "import gzip,shutil; shutil.copyfileobj(gzip.open('tests/staged.img.gz','rb'),open('staged.img','wb'))"
```

Linux shell: `NG_STAGED_NTFS="$PWD/staged.img" cargo test --locked --all-targets`.
Windows PowerShell: `$env:NG_STAGED_NTFS = "$PWD\staged.img"; cargo test --locked --all-targets`.

The optional external TabState samples are **not** required. The bundled fixtures are disposable synthetic examples. See [fixture provenance](docs/FIXTURES.md) and [evidence from this release](docs/VALIDATION.md).

## Improve NoteGhost

**New to the project?** Start with one of these small, independent tasks: [cross-platform checksum checklist](https://github.com/harsh-h4x/NoteGhost/issues/2), [feature request template](https://github.com/harsh-h4x/NoteGhost/issues/3), or [keyboard accessibility review checklist](https://github.com/harsh-h4x/NoteGhost/issues/4). [See all good first issues](https://github.com/harsh-h4x/NoteGhost/labels/good%20first%20issue).

Have a parser compatibility issue, false positive, missing recovery, or an idea? Open a GitHub issue with a synthetic example and version information. Contributions that improve forensic correctness, input handling, reproducible tests and usability are especially welcome. See [CONTRIBUTING](CONTRIBUTING.md), [SECURITY](SECURITY.md), and [CHANGELOG](CHANGELOG.md).

If it helps your work, star the project so other Windows users and investigators can find it. Please do not publish private artifacts, original client evidence, or personal screenshots in issues.

---
MIT license. Independent community project; not affiliated with Microsoft. No guarantee of recovery or evidentiary admissibility.
