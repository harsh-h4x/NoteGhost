# Synthetic fixture provenance

The original NoteGhost 0.9 source archive includes `examples/*.bin` and `tests/staged.img.gz`. These are inherited synthetic examples, not samples taken from a personal device. The prior release describes the 32 MiB filesystem image as produced with mkntfs and deliberate flag/allocation modifications for known deleted records, reused clusters and free-space keyword fragments. Ground-truth assertions are in `tests/deep.rs`. The compressed image in the 0.8 and 0.9 packages decompresses to the same SHA-256:

```
d6ee16051a05c4d845cfd4850e3cf6735c4737f223fcdc5608f81e5a4ad2cd78
```

Do not mount the image. Use `NG_STAGED_NTFS` to point to its extracted copy for tests. The binary TabState fixtures include a valid illustrative note, edit history and a damaged partial record. Optional external fixtures, if supplied via `NOTEGHOST_FIXTURES`, are not bundled. External format research references are listed in the user guide. No personal test screenshots are included.
