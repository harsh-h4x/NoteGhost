FROM debian:bookworm-slim@sha256:8fc23199a66929a35c183c2592c022cd5a99f07fd512fc0e1b9cee4b7329fe2c
LABEL org.opencontainers.image.source="https://github.com/harsh-h4x/NoteGhost" \
      org.opencontainers.image.description="NoteGhost release candidate: offline read-only Notepad artifact and NTFS evidence review CLI" \
      org.opencontainers.image.licenses="MIT" \
      org.opencontainers.image.version="1.0.0-rc.1"
RUN apt-get update && apt-get install -y --no-install-recommends libgcc-s1 && rm -rf /var/lib/apt/lists/* \
    && mkdir -p /work && chown 65532:65532 /work
COPY --chmod=0755 noteghost-cli /usr/local/bin/noteghost-cli
COPY LICENSE /usr/share/doc/noteghost-cli/copyright
WORKDIR /work
USER 65532:65532
ENTRYPOINT ["/usr/local/bin/noteghost-cli"]
