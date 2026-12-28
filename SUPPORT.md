# Support

Start with the README and the guides in `docs`. Check `CHANGELOG.md` if recovery behaviour changed after an update.

## Reporting a problem

Search existing issues first. A useful report includes:

- the NoteGhost version or commit
- your Windows 11 build and the Notepad version
- whether you used the CLI, TUI, or GUI
- the command or options you used, with private paths removed
- whether the tab was unsaved, saved, closed, or recovered after a restart
- the smallest synthetic buffer or edit sequence that reproduces the problem
- the output, warning, or error you saw, and what you expected

For reconstruction problems, describe the order of edits and which retained state was missing, duplicated, or shown out of order.

## Protect recovered data

TabState files, binary buffers, screenshots, and recovered notes can contain private text, credentials, and file paths. Do not attach real recovery data to an issue. Create a synthetic example with invented text, or share only the structural details needed to reproduce the parser behaviour.

## Feature requests

Open an issue describing the recovery workflow, the Notepad state involved, and the output or export format you need.

## Security and contributing

Report vulnerabilities by following `SECURITY.md`, not in a public issue. See `CONTRIBUTING.md` for development and pull request guidance.
