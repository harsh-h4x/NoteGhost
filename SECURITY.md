# Security policy

NoteGhost is an unsigned pre-release project intended for authorized, local inspection of artifacts. Use it on your own data or data you are permitted to examine. Prefer source-reviewed packages and an isolated test environment for untrusted evidence. Do not run as administrator unless required for a deliberately selected live volume. The default workflow does not require administrator access to inspect most current-profile artifacts.

For suspected security vulnerabilities (unsafe parser behavior, source writes, path traversal, disclosure), use GitHub private vulnerability reporting if enabled on the repository. Otherwise open a minimal issue requesting a private contact method without exposing the vulnerability details or sensitive data. Include versions, a synthetic reproduction, actual/expected behavior and impact. Do not post undisclosed vulnerabilities or personal evidence publicly.

The project cannot guarantee forensic admissibility, complete recovery or signed chain of custody. Hash manifests help detect accidental changes, but anyone able to alter a bundle could alter its unsigned manifest.
