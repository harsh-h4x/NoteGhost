# Contribute to NoteGhost

We value recovery correctness over adding feature counts. First check existing issues, then share a **synthetic** reproduction: Windows build, Notepad version, NoteGhost version, source mode (tab, file, image or live volume), expected result and observed result. Never attach private notes, client data, raw personal disks, credentials or names.

For a parser change, add a bounded malformed-input and successful-recovery test. For NTFS changes, run against `tests/staged.img.gz` after extracting it to a disposable image, and compare source SHA-256 before and after. Never measure reliability using successive scans of a changing drive. Preserve the distinction between resident bytes, candidate clusters, fragments and metadata. Keep the default UI simple and read-only.

Run `cargo fmt --all -- --check`, `cargo test --locked --all-targets` with `NG_STAGED_NTFS` set and, on Windows, `cargo build --release --locked --bins`. Include actual results in the PR; explicitly mark untested Windows behavior. Small PRs with a regression test are easier to review. Do not expose personal or third-party data and respect the MIT license.
