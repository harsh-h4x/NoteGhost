# Changelog

## 1.0.0-rc.1 — release candidate

- Default profile-focused scan; all fixed drives require explicit selection. Ordinary scans support cancellation and bounded result/entry counts.
- Removed permanent-delete implementation and controls. Existing file and evidence export retains create-new semantics.
- Added offline `noteghost-cli` for retained Notepad tab and raw NTFS partition image analysis, SHA-256 source comparison, per-result classification, manifest export and verification.
- Added CLI end-to-end, tamper detection, malformed-input, partial-result, cancellation and fixed-fixture tests.
- Added accessible project guide, validation matrix, contribution and security docs, issue template and CI workflow.
- Existing v0.9 recovery, search, preview, history and reporting remain; live-drive reliability is not guaranteed. Native Windows GUI validation is still required before a stable release.
