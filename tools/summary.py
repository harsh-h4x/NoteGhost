"""Example standalone report extension. Read a NoteGhost JSON export, emit totals."""
from collections import Counter
import json
from pathlib import Path
import sys


def summarize(rows):
    return dict(findings=len(rows), bundles=len({r['manifest_sha256'] for r in rows}),
                bookmarked=sum(r['bookmark'] for r in rows),
                classifications=dict(Counter(r['classification'] for r in rows)),
                undated=sum(not r['local_reference_time'] for r in rows))


if __name__ == '__main__':
    print(json.dumps(summarize(json.loads(Path(sys.argv[1]).read_text(encoding='utf-8'))),
                     indent=2, sort_keys=True))
