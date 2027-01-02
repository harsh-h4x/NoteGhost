"""Run against the two bundled tab fixtures and optional unpacked staged image."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import time

import review


def run(binary, image=None):
    root = Path(__file__).resolve().parents[1]
    results = []
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        db = review.database(folder / 'test.db')
        try:
            def trial(name, source, *options):
                before = review.digest(source)
                dest = folder / name
                start = time.perf_counter()
                subprocess.run([binary, 'image' if options else 'tab', source, dest, *options],
                               check=True, stdout=subprocess.PIPE)
                elapsed = time.perf_counter() - start
                _, meta, rows = review.verify(dest)
                if review.digest(source) != before or meta['started_input_sha256'] != before:
                    raise ValueError('Source digest mismatch')
                review.ingest(db, dest)
                results.append(dict(fixture=name, sha256=before, seconds=elapsed, count=len(rows)))
                return dest, rows

            for name, text, partial in [('demo', 'NoteGhost • Demo 😀!', False),
                                        ('partial', 'NoteGhost • Demo 😀', True)]:
                dest, rows = trial(name, root / 'examples' / (name + '.bin'))
                if len(rows) != 1 or (dest / rows[0]['export']).read_bytes() != text.encode():
                    raise ValueError('Unexpected tab bytes')
                if (rows[0]['classification'] == 'Partial') != partial:
                    raise ValueError('Incorrect tab quality')
            if image:
                if review.digest(image) != 'd6ee16051a05c4d845cfd4850e3cf6735c4737f223fcdc5608f81e5a4ad2cd78':
                    raise ValueError('Use the unpacked staged fixture')
                dest, rows = trial('staged', image, '--phrase', 'Marker-987')
                expected = {'tiny.txt': b'inline note\n', 'big.txt': b'NTFS large file\n' * 400,
                            'lost.txt': None}
                hits = 0
                for row in rows:
                    data = (dest / row['export']).read_bytes() if row['export'] else None
                    if row['classification'] == 'Fragment':
                        if not data or b'Marker-987' not in data:
                            raise ValueError('Unexpected fragment')
                        hits += 1
                    elif expected.pop(row['path'].split(chr(92))[-1]) != data:
                        raise ValueError('Incorrect NTFS recovery')
                if hits != 2 or expected:
                    raise ValueError('Missing NTFS result')
            review.export(review.timeline(db), folder / 'case.json')
        finally:
            db.close()
    print(json.dumps(results, indent=2))


if __name__ == '__main__':
    run(Path(sys.argv[1]).resolve(), Path(sys.argv[2]) if len(sys.argv) > 2 else None)
