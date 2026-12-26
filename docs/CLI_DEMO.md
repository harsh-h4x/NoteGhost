# Offline CLI demonstration

![Actual CLI output rendered as a terminal view: version 1.0.0-rc.1, evidence export, verified three files and unchanged source](../assets/demo/terminal.png)

[Animated transcript replay](../assets/demo/terminal.gif) · [Captured stdout](../assets/demo/transcript.txt) · [Capture metadata](../assets/demo/capture.json) · [Original longer MP4 demonstration](../assets/NoteGhost-CLI-demo.mp4).

This view was rendered from an actual fresh run, not a Windows GUI screen
capture. It used the release's Debian amd64 package, Linux x86_64, and the
public bundled **synthetic** `examples/demo.bin` at source revision
`66db24705ecbed4c685bf9ced1b5279f71d9babe`. No private notes, live drives,
network services, or privileged access were involved in the analysis.

The released package SHA-256 was checked against the public release checksum:
`14267b8187755241f0b9727225c47f7cdb5f51ba7a2ae122cd44ff2f8ef66681`.

## Repeat it

Download the CLI package and checksum from the [release page](https://github.com/harsh-h4x/NoteGhost/releases/tag/v1.0.0-rc.1). Verify the file's SHA-256 before extraction. In a fresh working directory containing the packaged `noteghost-cli` executable and a copy of the project's `examples/demo.bin`:

```sh
./noteghost-cli --version
./noteghost-cli tab demo.bin case-recording-2
./noteghost-cli verify case-recording-2
grep '^source_integrity' case-recording-2/run.tsv
ls -1 case-recording-2
```

Use a new output directory every time. The bundled synthetic example yielded
one text result and three exported files checked against the unsigned
SHA-256 manifest; the run report marked the input unchanged. This is evidence
of the tested workflow, not a claim of original evidence authenticity,
native Windows GUI behavior or recovery of overwritten data.

The PNG and GIF use the captured terminal command output, with line wrapping
and presentation timing added for readability. The actual unwrapped output
is linked above.
