# Download and checksum checklist

NoteGhost release archives are versioned and use a `noteghost-<version>/` top level directory. Every release publishes a `SHA256SUMS` file next to its archives. Verify the archive before you extract or run it.

## Before you download

- [ ] Use the release page for the exact version you want.
- [ ] Choose the archive for your platform, for example `noteghost-<version>-x86_64-unknown-linux-gnu.tar.gz`, `noteghost-<version>-aarch64-apple-darwin.tar.gz`, or `noteghost-<version>-x86_64-pc-windows-msvc.zip`.
- [ ] Download `SHA256SUMS` from the same release into the same folder as the archive.
- [ ] Do not use a checksum copied from a chat message, mirror, or older release.

## Verify on Linux or macOS

From the folder that contains the archive and `SHA256SUMS`:

```sh
sha256sum --check SHA256SUMS
```

On macOS, if `sha256sum` is not available:

```sh
shasum -a 256 --check SHA256SUMS
```

The line for your archive must end in `OK`. The check may also report missing files if `SHA256SUMS` lists archives you did not download. That is expected. A `FAILED` line for your archive is not.

## Verify on Windows

In PowerShell, from the folder that contains the archive:

```powershell
Get-FileHash .\noteghost-<version>-x86_64-pc-windows-msvc.zip -Algorithm SHA256
```

Open `SHA256SUMS`, find the line for the same file name, and compare the whole hash. Case does not matter. Every character must match.

## If verification fails

1. Stop. Do not extract or run the archive.
2. Delete the archive, then download it again from the release page. A truncated download is the most common cause.
3. Download `SHA256SUMS` again from the same release and repeat the check.
4. If it still fails, keep the file name, version, and the hash you computed, and report them in an issue. Do not attach the archive itself.

## After verification

Extract the archive, then run the binary from the extracted `noteghost-<version>/` directory:

```sh
./noteghost --version
```

On Windows, run `.\noteghost.exe --version` from that directory. See [package channels](PACKAGES.md) for the portable ZIP, Scoop, and winget status.
