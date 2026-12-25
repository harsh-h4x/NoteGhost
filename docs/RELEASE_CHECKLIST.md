# Native Windows release gate

Before promoting the RC to stable or publishing claims:

1. Record exact Windows build, Notepad package version, and release checksums. Test the source-reviewed ZIP in a clean Windows 11 x64 VM or sandbox as a normal user.
2. Create an unsaved tab and a saved dummy note with unsaved edits. Include non-ASCII characters and blank lines. Close the window normally, copy TabState artifacts, hash originals, and compare GUI preview plus CLI exports with expected text. Confirm hashes unchanged.
3. Run Start Scan first with default scope; check explicit wider-scope checkbox and cancellation, selection, preview, export and no-overwrite behavior. Do not use production evidence or make destructive system changes.
4. Analyze the included frozen NTFS image in both GUI and CLI using `Marker-987`. Confirm resident `tiny.txt`, candidate `big.txt`, metadata-only `lost.txt` and two fragments; `active.txt` should not appear. Check source SHA-256 unchanged. Compare both GUI and CLI with the expected fixture content.
5. Test a damaged TabState record. It must be labeled partial or rejected, not presented as complete. Test no-match, metadata-only and report verification after simulated tampering.
6. Capture synthetic screenshots for the README only; remove private paths, identifiers and notes. Check packaging, license, release notes and hashes. Windows code signing / reputation is not part of this candidate. Do not instruct anyone to disable SmartScreen.
7. Announce a release only after confirming what actually passed. Do not promise deleted text survives SSD TRIM or overwrite. Request feedback through synthetic reproductions and disclose known limitations.

A successful frozen-image test cannot establish recovery on every live disk, Notepad version, or filesystem. Failure to recover a previously visible marker on a changing live disk is not proof of a regression or an overwritten record without controlled evidence.
