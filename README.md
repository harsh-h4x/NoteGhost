# NoteGhost

Recover retained text from Windows 11 Notepad TabState files. Inspect the original bytes, replay verified edits and export UTF-8 copies offline.

[Download the Windows x64 preview](https://github.com/harsh-h4x/NoteGhost/releases/tag/v0.1.0) · [Windows build](https://github.com/harsh-h4x/NoteGhost/actions)

## NoteGhost 0.1.0 • Windows x64 preview

Read retained Windows 11 Notepad TabState files locally. No installation, administrator privileges or network service required. This preview is unsigned. Keep the console window open during GUI use.

## One-minute check

1. Extract the portable ZIP. Double-click NoteGhost.exe and select Open folder, then examples.
2. Select demo.bin. Expect “NoteGhost • Demo 😀!” with one edit. Export UTF-8 to a new name and check the text. Font support may vary.
3. Select partial.bin. Expect PARTIAL and the same text without the final exclamation mark. The incomplete edit was skipped.

## Recover your notes

Use Scan my tabs for the current profile or drop copied .bin files into the window. Default folder is %LOCALAPPDATA%\Packages\Microsoft.WindowsNotepad_8wekyb3d8bbwe\LocalState\TabState. Prefer a separate snapshot because Notepad may update its live files. The scan is nonrecursive. Choose one buffer at a time. Compare the preview, SHA-256 of the input bytes and raw hex. Text search is case-sensitive and wraps. Copy text sends the entire note to the system clipboard, which can sync if enabled. Export writes a new UTF-8 file and refuses existing names. Keep exports outside the source folder.

## PowerShell

    .\NoteGhost.exe --help
    .\NoteGhost.exe .\examples\demo.bin --text
    .\NoteGhost.exe --scan --out .\Recovered
    .\NoteGhost.exe C:\Case\TabState --out .\CaseExport

Diagnostics and hashes go to stderr. Text on stdout is concatenated for multiple files. Use --out for separate notes. Partial exports have a .partial.txt suffix. Exit 1 indicates at least one partial, unsupported or failed operation. A failed write may leave an incomplete output. Review results before relying on them.

## Format and limits

The Rust reader expects NP, a variable-length sequence number, a saved flag and either saved-file metadata or an untitled field. It reads selection and configuration, then a length-prefixed UTF-16LE snapshot. Supported layouts include config 2 and 3. CRC32 is stored big-endian over the snapshot record after the sequence field. Each appended edit has a UTF-16 position, delete count, insertion length, inserted units and its own CRC32. Lengths use unsigned LEB128. Replay stops before an invalid edit. A bad base record yields raw hex only. A missing whole edit cannot be detected by CRC. A checksum is not proof of authenticity or completeness.

No deleted disk carving, WindowState decoding or saved-file fallback. Embedded paths are displayed only. Some .bin files are auxiliary records or newer unsupported formats. Empty buffers may have no recoverable text. Inputs over 32 MiB are skipped. Replay has a work limit. Use the CLI for large inputs or if OpenGL is unavailable. Complex scripts and emoji may render imperfectly in the preview. Inspect the UTF-8 export in a suitable editor.

## Build from source

Use current stable Rust on Windows x64 with MSVC C++ build tools and Windows SDK. From the source folder run

    cargo test --locked
    cargo build --release --locked
    .\target\release\noteghost.exe

Non-Windows builds provide the CLI only. CI builds and uploads an artifact on GitHub. The initial main branch push publishes a preview only after the Windows tests and CLI smoke check pass.

## Validation and credits

Ten automated tests cover Unicode, edits, damaged data, limits and export protection. The Linux CLI parsed 11 external sample buffers without checksum warnings. This does not establish compatibility with every Notepad version. Windows GUI execution remains unverified.

Format research and external sample corpus by AbdulRhman Alfaifi at https://github.com/AbdulRhmanAlfaifi/notepad_parser and background at https://github.com/ogmini/Notepad-Tabstate-Buffer . The two example buffers included here are synthetic. Project code is MIT licensed. Dependencies retain their own licenses.
