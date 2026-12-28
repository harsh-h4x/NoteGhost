# Frequently Asked Questions

## What does NoteGhost recover?

NoteGhost recovers unsaved Windows 11 Notepad content from the TabState and binary buffer files Notepad keeps on disk. It can reconstruct retained edits and show what changed between buffer versions.

## Does NoteGhost modify my files?

No. NoteGhost is read only by design. It never writes to the Notepad state files it inspects.

## Which platforms are supported?

NoteGhost targets Windows 11 Notepad. The parser and test fixtures can run elsewhere, but live recovery needs the Windows Notepad state files.

## How do I run it?

Build it with Cargo as described in the README, then point it at a TabState folder or let it discover the default Notepad location.

## Why is some recovered text garbled?

Buffers can contain partial or overwritten data. NoteGhost reports confidence and highlights uncertain regions so you can judge what is trustworthy.

## Is my recovered text sent anywhere?

No. NoteGhost works locally and has no network features. Treat recovered output as sensitive and store it accordingly.

## How do I report a problem?

Open an issue with your Windows and Notepad versions and a description of the buffer you tried to recover. Do not attach private notes.
