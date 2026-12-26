# Keyboard navigation review checklist

Use this checklist for a manual review of the Windows GUI with synthetic data only. Do not use real notes or evidence for an accessibility review. Record the NoteGhost version, Windows version, display scaling, and each result as pass, fail, or not tested.

## Setup

- [ ] Start from a fresh launch with the mouse set aside.
- [ ] Use a synthetic sample so screenshots and notes contain no private data.
- [ ] Note where focus starts when the window opens.

## Focus order and visibility

- [ ] Press `Tab` through every control. Focus moves in a logical reading order and never disappears.
- [ ] Press `Shift+Tab` to move backwards through the same controls without getting stuck.
- [ ] The focused control is always clearly visible at 100 percent and 200 percent display scaling.
- [ ] Focus is never trapped in a list, table, text area, or dialog. There is always a keyboard way out.
- [ ] Disabled controls are skipped or clearly announced as unavailable, and do not receive invisible focus.

## Operating controls

- [ ] Buttons and checkboxes can be activated with `Space` or `Enter`, as appropriate for the control.
- [ ] Lists and tables can be navigated with the arrow keys, and the selected row is visible.
- [ ] Search, grouping, and filter controls can be reached, changed, and cleared by keyboard.
- [ ] A scan can be started, and any cancel or stop control can be reached while it runs.
- [ ] Recover and export actions can be completed by keyboard, including file dialogs.
- [ ] Dialogs open with focus inside them, `Esc` closes them where cancelling is safe, and focus returns to the control that opened the dialog.
- [ ] Error and warning messages can be read and dismissed by keyboard, and focus does not jump to an unexpected place.

## Reading the results

- [ ] Preview text can be scrolled and selected by keyboard without changing the recovered content.
- [ ] Long paths, hashes, and table cells remain readable when the window is resized.
- [ ] Status is never shown by colour alone. Text labels explain scan, recovery, and verification states.
- [ ] With a screen reader, buttons, checkboxes, tables, and status messages have meaningful names.

## Reporting a problem

Open an issue with the version, Windows version, display scaling, the exact key sequence, where focus went, and what you expected. Attach a screenshot only if it contains synthetic data.
