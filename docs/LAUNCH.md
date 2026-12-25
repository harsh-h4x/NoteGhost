# Public launch kit (after native release gate)

**Repository description:** Local, read-only Windows Notepad recovery and digital-forensics evidence review with an offline, verifiable CLI.

**Suggested topics:** `windows`, `notepad`, `digital-forensics`, `dfir`, `ntfs`, `data-recovery`, `rust`, `open-source`, `incident-response`, `forensic-tools`

**Release title:** NoteGhost v1.0.0-rc.1 — read-only recovery and evidence bundles

**Release description:**
- Start Scan remains a simple profile-focused preview; full drives are opt-in.
- Recover preserved Notepad session text and earlier edits; inspect accessible file history and experimental NTFS image results.
- Offline CLI scans copied artifacts and produces findings, source SHA-256 and output manifest verification.
- Includes a deterministic synthetic NTFS fixture and sample tab records for reproducible testing.
- Unsigned release candidate; does not promise overwritten or SSD-discarded recovery. See the validation matrix for the actual checks completed.

**Organic outreach draft** (use only after the Windows smoke gate):

> I’ve been building NoteGhost, a local open-source tool for reviewing surviving Windows Notepad artifacts. It now separates retained text, deleted NTFS candidates, fragments and metadata-only results, with an offline CLI for evidence exports and SHA-256 verification. I’d welcome synthetic repros, bug reports and contributions from Windows and DFIR practitioners. https://github.com/harsh-h4x/NoteGhost

**Launch order:** native test → tag as pre-release → attach ZIP and checksums → set repository description/topics → publish a 30–60 second demo on synthetic fixtures → share to relevant DFIR communities where project announcements are allowed → triage feedback. Never buy or automate stars, forks, traffic or downloads; publish useful releases and reproducible evidence instead. Do not use screenshots of actual user notes, real disk artifacts or unapproved third-party branding.
