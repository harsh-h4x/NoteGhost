# NoteGhost 1.0 release candidate — detailed user guide

Extract the ZIP and open NoteGhost.exe. Click **Start Scan** once. The default includes Notepad sessions, text files in the current Windows profile, its Recycle Bin records on fixed volumes, and applicable shadow copies. Choose **Scan all fixed drives** explicitly to broaden the search. Select a result to read its full available text. Results appear during scanning. Let the scan finish for the shadow-copy results. Close the window to exit. A new scan replaces the old results. No installation or prior monitoring required.

## Review and recover

- Personal notes uses filename and folder heuristics to hide common application files. It retains Notepad sessions. Disable it to see everything. It cannot determine who wrote a file.
- Recoverable only excludes known metadata-only entries and oversized results. Read access, text decoding and the integrity of recovered bytes can still vary.
- Sort by priority, newest, oldest, largest or smallest. Sizes refer to file streams, tab buffers or reconstructed fragments. Missing size and time values sort last.
- Check individual rows or use Select visible, then Recover selected. Only checked, visible rows are included. Expand grouped copies before selecting if you want every copy. In builds from this branch, a new folder contains numbered result files, findings.tsv, run.tsv and SHA256SUMS.txt. Use the export column to match each copy to its original path. Run `noteghost-cli verify <folder>` to check the bundle. The published RC still uses Report.tsv. Review the output for errors. Wait for completion before closing.
- Export report covers all visible rows, including file records without data. It writes a UTF-8 tab-separated table with source details, local reference time, size, recovery condition, SHA-256 of available bytes, output status and UTC report time. Tab and fragment hashes cover reconstructed text. Live files are read at export time. Current and snapshot text files hashed during the directory scan must still match those hashes. Recycle Bin files are read on demand. GUI source_integrity is not_checked because the full source was not hashed before and after analysis. A read failure stops the export. Treat any partial folder as incomplete. Paths and hashes may be sensitive. Reports are unsigned.
- Deep Scan prefers a long filename when present. It follows surviving parent references with sequence checks. A reconstructed path reflects surviving metadata. A moved directory can affect it. If a surviving $I record matches the $R suffix, parent reference and size, NoteGhost displays the recorded original path and preserves the bin name in the evidence line. It leaves uncertain matches unresolved.
- For NTFS records the date filter uses the modification time from standard information with a filename-record fallback. Creation and access times are shown where available. None establishes deletion time. A matching bin record can supply a separate UTC recycling time. Free-space fragments have no reliable timestamp.
- Test fixtures in tests/deep.rs simulate both matching and mismatched bin metadata. No installation or live drive is needed to run these checks.

## Offline batch review (development builds)

Run `noteghost-cli batch <copied-folder> <new-output-folder>` on a flat folder of copied TabState files. Every .bin entry is attempted, including temporary records that may be unsupported. Use a separate output location. A nonzero exit can indicate partial success. Check index.tsv for failures and each bundle's run.tsv for partial recovery. A verified bundle can contain a partial note. The index is a convenience list outside the individual manifests. Verify a child directory with `noteghost-cli verify <new-output-folder>/tab-000001`. Keep all outputs private.

## Deep Scan (experimental)

Start Scan still searches normal Windows sources. Deep Scan replaces the current list and reads one NTFS partition. Choose a drive letter or a raw partition image with the NTFS boot sector at offset zero. Whole-disk images with a partition table, E01, VHD and encrypted images are unsupported. For a live volume, Windows may require running as administrator. Prefer a static image. Busy drives can change during a scan.

Leave the phrase blank for deleted .txt records only. For an additional scan of free clusters enter an exact, case-sensitive phrase of 4–128 characters. The phrase applies only to fragments. All deleted .txt records still appear. Use Cancel to stop at the next batch. Progress restarts at zero when the free-space phase begins.

- Deleted · inline means text survived inside an unused NTFS file record.
- Deleted · candidate means the record points to currently free clusters. Their contents may be stale, unrelated or partially overwritten. Check the preview.
- Record only means text is unavailable, unsupported or unsafe to associate with the filename.
- Fragment shows a bounded UTF-8 rendering of surrounding bytes and the volume-relative match offset. UTF-8 and UTF-16LE searches can produce false positives. These hits establish neither the original filename nor the editor. Do not assume they are complete notes.

Reset date filters to see undated results. Recover as preserves candidate file bytes. Fragment output is reconstructed text. Deep results never enable permanent deletion. Save to another physical disk. The app checks drive letters, which cannot establish physical separation. Do not install or save files on a disk with important missing data.

This preview supports common NTFS layouts. It skips damaged records, sparse, encrypted and compressed data and does not follow extension records. A fragmented system stream requiring multiple attribute records may stop the scan. Limits include a 128 MiB allocation bitmap, 32 MiB per file, 128 MiB retained content and 10,000 hits. Unallocated space scans can take hours. Overwritten or discarded bytes cannot be recreated.

## Review notes

1. Wait for Start Scan to finish. Type a phrase in **Search inside all notes** and press Enter or Find. This searches the decoded text of available results including retained before-edit versions. Matching preview lines appear in gold when they contain the whole phrase. A phrase across a visual wrap can match without a highlight. The filename and local date fields narrow these results. Reset clears all filters.
2. **Group identical notes** collapses copies by SHA-256 of the exact decoded text. Uncheck Group identical text to see all the paths. Encoding and BOM differences can group together. Whitespace and line endings count. Grouping never deletes copies.
3. **Deleted words** shows every retained removal or replacement in the selected Notepad session, including edits after the selected step. Positions count UTF-16 units from zero. CR and LF indicate line breaks. An ordinary saved text file does not carry this edit history.
4. Choose **Pin for comparison** on one version. Select another result and click **Compare**. Red minus lines belong to the pinned version and green plus lines belong to the selected one. A pinned copy remains in memory until Unpin, rescan or exit. Comparison accepts 4 MiB and 100,000 lines combined.
5. **Hidden** marks common zero-width, direction and control characters with Unicode codes. These can occur in normal writing and emoji. The count is for occurrences, not unique characters.

Return to **Preview** for file actions. The review views do not change export contents. Search and grouping read the files when started. Run Find again if a file changes. These tools cannot reconstruct overwritten data or recover a tab with no surviving evidence.

## Find and recover

Enter a year (2026), date (2026-12-23), or local date and time (2026-12-23 19:15 or 2026-12-23 19:15:30) in From and Until. Both endpoints are inclusive. Leave either blank for no limit. Use the same year in both fields for that entire year. Today sets both dates. Reset removes all filters. Search matches filename or path. Unknown timestamps appear only without time bounds.

Times reflect deletion for recycled items, snapshot creation for other historical snapshots, session file modification for current tabs, and modification for saved files. All retained steps from one session file share its timestamp. The source line may also show UTC.

- Recover as saves a new copy anywhere you choose, including Downloads. File copies preserve bytes. Tab versions use reconstructed UTF-8 text.
- Export UTF-8 writes decoded text. Both options require a new destination name.
- Clear result hides one row until the next scan and leaves files alone.
- NoteGhost no longer provides in-place deletion. Clearing a result only hides it. Recover and export to a new file; do not write to the drive holding missing evidence.

## Reading the results

- **Deleted** means the signed-in user's Recycle Bin contains a deletion record and the corresponding item. Deleted folders are checked for .txt children. **Record only** means the content was not found.
- **Modified** means an existing Windows shadow copy had different bytes at the same path. The preview shows the older text. **Missing now** means the path is absent today. It could have been moved or renamed.
- **Before edit** shows the retained Notepad text immediately before a recorded removal or replacement. **Partial** means the parser could read only part of the record or replaced invalid Unicode. **Unsaved** identifies a retained untitled buffer. **Earlier tab** comes from an existing Windows snapshot.
- **Saved** lists current .txt candidates last. Any editor can create a .txt file. Only the Notepad session records link text directly to Notepad.

## Limits

The scanner reads the current Windows 11 Notepad profile, current profile text files, the current user's Recycle Bin and existing local volume shadow copies where permissions allow. All fixed drives are opt-in. Common system directories at a scan root are skipped. It uses Windows PowerShell and CIM for the snapshot list. There is no network upload, monitor, automatic backup, driver or in-place restore. Plain text and Recycle Bin items are read again on selection, so changes during the scan may affect previews. Notepad buffers stay in memory for that scan. The app cannot recreate a discarded tab with no surviving record. Start Scan does not carve sectors. The explicitly selected experimental Deep Scan reads NTFS partition data but does not bypass filesystem or OS permissions.

The scan skips inaccessible items, symbolic links, reparse points, offline files, System Volume Information and files over 32 MiB. The skipped count includes read failures and limits, not all exclusions. Tab buffers are capped at 128 MiB combined, approximately 30,000 result rows and 1,024 earlier states per tab. Saved files outside TabState must have a .txt extension. Supports UTF-8 and BOM-marked UTF-16. Windows-1252 fallback is an estimate. Very long scans can take time. No results does not prove no previous text existed.

Unsigned release candidate. Native Windows GUI and live-volume runtime verification for this build are pending. For a safe test, create a disposable .txt with a distinctive phrase and move it to the Recycle Bin, leaving it there. Run Start Scan and select its Deleted entry. The original remains in the bin.

## Source

Build on Windows with stable Rust and MSVC tools using cargo build --release --locked. Run cargo test --locked with the staged fixture environment variable set, as described below. The optional NOTEGHOST_FIXTURES environment variable accepts newline-separated paths to public TabState samples. Sources for format research include https://github.com/AbdulRhmanAlfaifi/notepad_parser and https://github.com/ogmini/Notepad-Tabstate-Buffer . Synthetic fixtures are included in the source package. MIT license.

## Reproducing the NTFS check

tests/staged.img.gz contains a disposable 32 MiB NTFS partition made with mkntfs and four test files. Record flags and allocation bits were deliberately edited to simulate deletion and reuse. Two text markers were inserted into free space. Do not mount it. Extract the gzip file to a scratch path, set NG_STAGED_NTFS to that uncompressed path and run cargo test --locked. With Deep Scan and the phrase Marker-987 the expected results are tiny.txt (inline), big.txt (candidate), lost.txt (record only) and two fragments. active.txt must stay hidden.

NTFS format reference: https://github.com/libyal/libfsntfs/tree/main/documentation


## Scope and cancellation

The ordinary scan checks at most 30,000 result rows and 2,000,000 directory entries. Use Cancel to request stopping; pending operating-system operations, including a shadow-copy query, may delay return. A cancelled or limited scan is incomplete. The CLI works on copied artifacts or regular partition images only and creates a new evidence directory with findings, scan status and unsigned SHA-256 verification manifest.
