# Validation — NoteGhost 1.0.0-rc.1

Run date: 25 December 2026. Linux x86-64 build environment; stable Rust 1.101.0. Windows binaries were cross-compiled with LLVM-MinGW (Windows GNU LLVM target). No Windows machine was available for interactive GUI execution in this run.

| Check | Result | Evidence / limitation |
| --- | --- | --- |
| v0.8 baseline | PASS | 30 test functions passed against the frozen NTFS fixture, with optional external tab tests not exercised. |
| v0.9 baseline | PASS | 33 test functions passed using identical image bytes; optional external tab tests not exercised. |
| RC formatting | PASS | `cargo fmt --all -- --check`. |
| RC tests | PASS | 41 test functions, zero failures. One optional external-samples test returned without supplied external samples; the staged-image tests were exercised. |
| Fixed NTFS fixture | PASS | Resident `tiny.txt`, candidate `big.txt`, metadata-only `lost.txt`, two keyword fragments; active file was excluded. |
| Linux CLI release | PASS | Compiled optimized binary; valid tab and image runs produced evidence bundles; `verify` passed. |
| Windows x64 cross build | PASS | Both GUI and CLI release binaries linked as x86-64 PE32+ (GUI and console subsystems respectively). |
| Source hash | PASS | SHA-256 unchanged across baseline and RC image scans; see below. |
| Export safety | PASS | Existing output rejected; partial results labeled; modified/extra files and unsafe manifest paths rejected by tests. |
| Published Windows GUI startup | BLOCKED | On 29 December 2026, the SHA-256-verified published archive extracted successfully on a Windows Server 2025 hosted runner; NoteGhost.exe exited code 1 before opening a window. A [diagnostic rerun](https://github.com/harsh-h4x/NoteGhost/actions/runs/52419344590/job/162151022213) captured `OpenGL(PainterError("egui_glow requires opengl 2.0+. "))`. No scan or fixture access was attempted. This identifies a graphics requirement on that environment, not a general Windows 11 result. |
| Native Windows GUI interaction & live drive | NOT TESTED | Requires a Windows 11 desktop with a supported OpenGL 2.0+ graphics driver, following the release checklist. |
| Code signing | NOT PERFORMED | Executables unsigned. |
| Independent forensic validation | NOT PERFORMED | Synthetic proof is not a claim of universal accuracy, chain of custody or suitability for court. |

The baseline comparison establishes both versions recovered the expected text on the known synthetic image. It does not establish why a particular marker disappeared between two earlier live-drive scans. Those scans did not hold the source bytes constant.

Fixture SHA-256 before and after:

```
d6ee16051a05c4d845cfd4850e3cf6735c4737f223fcdc5608f81e5a4ad2cd78
```

The CLI image smoke test exported five findings, four available text outputs and two TSV reports, and verified all six manifest-listed files. The tab smoke test exported a known Unicode note plus two TSV reports and verified all three files. Do not confuse successful integrity verification with evidence authenticity.

CI is included for native Windows and Linux reproducibility. The [release gate](RELEASE_CHECKLIST.md) explains the manual checks still required.
