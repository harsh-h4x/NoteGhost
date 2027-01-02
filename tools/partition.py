"""Stream a known partition range from a regular raw image into a new file."""
import argparse
import json
import os
from pathlib import Path

from review import checked, digest


def extract(source, dest, offset, length):
    checked(source)
    if offset < 0 or length <= 0 or offset + length > source.stat().st_size:
        raise ValueError('Range outside image')
    before = digest(source)
    with source.open('rb') as src, dest.open('xb') as out:
        try:
            src.seek(offset)
            remaining = length
            while remaining:
                block = src.read(min(remaining, 4 * 1024**2))
                if not block:
                    raise ValueError('Short read')
                out.write(block)
                remaining -= len(block)
            out.flush()
            if digest(source) != before:
                raise ValueError('Image changed')
        except BaseException:
            out.close()
            dest.unlink()
            raise
    return dict(source_sha256=before, offset_bytes=offset, length_bytes=length,
                partition_sha256=digest(dest))


if __name__ == '__main__':
    os.umask(0o077)
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('source', type=Path)
    p.add_argument('destination', type=Path)
    p.add_argument('offset_bytes', type=int)
    p.add_argument('length_bytes', type=int)
    a = p.parse_args()
    print(json.dumps(extract(a.source, a.destination, a.offset_bytes, a.length_bytes)))
