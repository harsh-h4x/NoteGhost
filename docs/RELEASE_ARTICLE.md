# NoteGhost release candidate: preserving uncertainty in artifact review

NoteGhost is an independent, MIT-licensed Windows Notepad artifact review project. A readable record may be partial; a filename may survive without readable contents. A checksum can help identify a change but cannot establish the original provenance of the evidence. NoteGhost is designed to keep these distinctions explicit.

## Who it is for

The release candidate is intended for device owners, digital-forensics practitioners working with authorization, and educators using synthetic examples. The Windows 11 x64 GUI is a preview; the separate offline CLI operates on supplied regular local files and writes its results to a new evidence directory. It requires no account or cloud upload.

## What makes the workflow useful

- **Evidence labels:** retained, partial, candidate, metadata-only and fragment results have different meanings. Missing text is not invented.
- **Repeatability:** reports and available text exports are paired with SHA-256 checksums. Verification checks the files against an unsigned manifest, not authenticity or a legal chain of custody.
- **Local operation:** use synthetic examples or authorized, frozen copies; do not share private notes or origin evidence in issues.
- **Honest limitations:** overwritten or SSD-discarded bytes cannot be reliably recovered, and a negative result does not prove that a note never existed.

## Release status

The published [validation matrix](VALIDATION.md) documents 41 automated test functions with no failures; one optional external-sample test was not exercised. Linux CLI smoke checks passed and Windows binaries were built. Native Windows GUI and live-volume testing, signing, and independent forensic validation remain outstanding. This candidate is best suited to controlled lab testing, not a guarantee of production evidence handling.

The [release](https://github.com/harsh-h4x/NoteGhost/releases/tag/v1.0.0-rc.1) provides Windows and Linux preview downloads, a Debian/Kali CLI package and SHA-256 checksums. A [public Linux amd64 CLI container](https://github.com/users/harsh-h4x/packages/container/package/noteghost-cli) has been published and smoke tested with synthetic input. The project-hosted Scoop bucket is available. Microsoft's [WinGet submission](https://github.com/microsoft/winget-pkgs/pull/517218) passed automated validation and is awaiting moderator review; it is not in the official catalog yet.

## Try it safely, give useful feedback

Read the [user guide](USER_GUIDE.md), try the bundled synthetic examples, and compare the resulting reports with the documented expectations. The most useful feedback now is about evidence-label clarity, report readability, accessible workflows and reproducible testing.

New contributors can start with the [good first issues](https://github.com/harsh-h4x/NoteGhost/labels/good%20first%20issue), or read [CONTRIBUTING.md](../CONTRIBUTING.md) for the contribution process. Please do not attach personal or client evidence. If NoteGhost is useful in your lab, a star or a constructive issue helps others discover it.

[Source repository](https://github.com/harsh-h4x/NoteGhost) · [Packages](PACKAGES.md) · [Release validation](VALIDATION.md)
