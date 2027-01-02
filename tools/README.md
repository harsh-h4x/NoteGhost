# Offline review for development builds

Use Python 3.10+ with SQLite. No Python packages or servers are needed. Run these examples from the extracted package or source root. Replace python with python3 if needed. Choose a writable case directory separate from read-only evidence. Use a read-only mount or hardware write blocker if preservation matters. The program cannot prevent changes made by other software.

On Windows, run `NoteGhost.exe --basic` for a native file picker that works without initializing the OpenGL viewer. Select a copied tab and a separate output folder. It exports the final retained text and verifies the bundle. The same option appears after a graphics startup error. The full viewer still requires OpenGL. Manual desktop testing remains pending.

## Open and revisit a case

First export with the CLI or use Recover selected or Export report in a development GUI build. For a batch, add each child bundle separately. The batch index is outside the manifests.

```sh
python tools/review.py add work.db case-demo
python tools/review.py list work.db
python tools/review.py annotate work.db 1 "Compare with saved version" --bookmark
python tools/review.py check work.db
python tools/review.py export work.db selected.html --bookmarks
python tools/review.py export work.db timeline.csv
python tools/review.py export work.db findings.json
python tools/summary.py findings.json
```

Add verifies manifest entries, file inventory, report counts and result associations. Identical manifests cannot be added twice. Check compares each current bundle to its imported manifest hash. The database stores absolute paths and report metadata, with no recovered file bodies. Preserve original folders. Exports are snapshots and do not recheck the sources. Run check first. Notes replace the previous value. Use --no-bookmark to clear a mark. This editable database is not a custody log. Paths, metadata and notes can be sensitive. Protect the case files and exported reports.

Timeline order uses the reported local reference time. A snapshot, a recycle record and a file modification have different meanings. Multiple steps can share a timestamp. Never infer individual edit times or compare across zones without normalization. Undated rows sort last. Report UTC records export time. CSV prefixes formula-like values with an apostrophe. Use JSON for unmodified report values.

## Detached signatures

With OpenSSL installed and your own signing key, keep the key and detached signature outside the bundle. Use a trusted public key obtained independently. Test with disposable data first.

```sh
python tools/review.py sign case-demo signing.pem case-demo.sig
python tools/review.py verify-signature case-demo trusted-public.pem case-demo.sig
```

Both commands check bundle contents. The signature covers the exact SHA256SUMS.txt bytes. It establishes a relationship to the signing key only. The Windows executable itself remains unsigned.

## Image and reporting interoperability

Use a regular raw copy and a known NTFS partition byte offset and byte length from your forensic imaging software. For example, to copy 32 MiB at a 1 MiB offset from a disposable test image:

```sh
python tools/partition.py disk.raw partition.img 1048576 33554432
```

Record the printed digests and range with the case. This reads the full source twice for verification and needs free space for the partition. Inspect the result with the CLI image command. E01 and VHD require an external raw export. The helper does not discover partitions or validate the filesystem.

Standalone reporting extensions consume a JSON array exported by review.py. See summary.py for an example. Each object includes the original findings columns and case_id, manifest_sha256, bundle, input, report_utc, event, status, bookmark, note and annotation_utc. Treat unknown fields as optional. No extension is loaded into the recovery process.

## Validation

Run `python tools/test_review.py` for case, partition and optional signature tests. Run `python tools/benchmark.py target/release/noteghost-cli staged.img` after building and unpacking the documented synthetic fixture. On Windows append .exe to the binary path. Omit staged.img for tab tests alone. The benchmark fails on unexpected bytes, recovery classes for the two tab fixtures, missing or extra NTFS findings, hash changes or failed import. Timings include CLI startup and export. This small regression dataset cannot estimate field accuracy or demonstrate independent validation.

BOM-less UTF-16 preview uses a heuristic for ASCII-heavy text. Preserve the original bytes for comparison. Binary data can resemble text. The ordinary GUI scan still reads Recycle Bin files on demand. Use copied sources for reproducible review.
