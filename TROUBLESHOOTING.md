# Troubleshooting

This guide covers common problems with NoteGhost, the local and read-only Windows Notepad artifact recovery tool.

## A scan finds nothing

- Confirm that you scanned the profile that was in use when the note was open.
- Try the wider scan scope only when you are authorised to inspect those locations.
- Remember that an empty result does not prove that a note never existed. Overwritten artifacts may no longer be readable.

## An export cannot be verified

- Use a new output directory for each export. NoteGhost does not overwrite an existing evidence directory.
- Check that SHA256SUMS.txt is present. A missing manifest indicates an incomplete export.
- Run the verify command against the export directory before moving or editing any exported file.

## The download checksum does not match

- Download the release archive and its checksums again from the same release.
- Compare the SHA-256 hash of the downloaded file with the published value before extracting it.
- Do not run a file whose checksum still does not match.

## Live disk access fails

Live disk access is experimental and usually requires administrator permission. Where possible, work from a partition image instead and keep the source unchanged.

## Still stuck

Open an issue with your NoteGhost version, operating system, the scan scope you used and the error message. Use synthetic samples only and never share private notes or client evidence.
