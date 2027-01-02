"""Offline case review for NoteGhost bundles. Python 3.10+."""
import argparse
import csv
import hashlib
import html
import json
import os
from pathlib import Path
import re
import sqlite3
import subprocess
import sys
from datetime import datetime, timezone


def digest(path):
    h = hashlib.sha256()
    with path.open('rb') as stream:
        for chunk in iter(lambda: stream.read(1048576), b''):
            h.update(chunk)
    return h.hexdigest()


def checked(path):
    if path.is_symlink() or not path.is_file():
        raise ValueError(f'Expected a regular file: {path}')
    return path


def verify(root):
    manifest = checked(root / 'SHA256SUMS.txt')
    if manifest.stat().st_size > 4 * 1024**2:
        raise ValueError('Oversized manifest')
    data = manifest.read_bytes()
    hashes = {}
    for line in data.decode('ascii').splitlines():
        match = re.fullmatch(r'([0-9a-f]{64})  (run\.tsv|findings\.tsv|result-[0-9]{6}\.txt)', line)
        if not match or match[2] in hashes:
            raise ValueError('Unexpected or duplicate entry')
        hashes[match[2]] = match[1]
    if not {'run.tsv', 'findings.tsv'} <= hashes.keys():
        raise ValueError('Missing report')
    if {p.name for p in root.iterdir()} != set(hashes) | {manifest.name}:
        raise ValueError('File inventory mismatch')
    tables = {}
    for name, expected in hashes.items():
        path = checked(root / name)
        if name.endswith('.tsv'):
            raw = path.read_bytes()
            actual = hashlib.sha256(raw).hexdigest()
            tables[name] = list(csv.DictReader(raw.decode().splitlines(), delimiter='\t',
                                                quoting=csv.QUOTE_NONE))
        else:
            actual = digest(path)
        if actual != expected:
            raise ValueError(f'Changed file: {name}')
    run = {r['field']: r['value'] for r in tables['run.tsv']}
    rows = tables['findings.tsv']
    if len(rows) != int(run['result_count']):
        raise ValueError('Result count mismatch')
    copies = set()
    for i, row in enumerate(rows, 1):
        name = row['export']
        if row['id'] != str(i) or None in row or None in row.values():
            raise ValueError('Invalid finding')
        if name:
            if name != f'result-{i:06}.txt' or hashes.get(name) != row['sha256']:
                raise ValueError('Invalid result association')
            copies.add(name)
    if copies != set(hashes) - {'run.tsv', 'findings.tsv'}:
        raise ValueError('Unreferenced copy')
    return hashlib.sha256(data).hexdigest(), run, rows


def outside(root, target):
    if target.resolve().is_relative_to(root.resolve()):
        raise ValueError('Keep outputs outside the evidence directory')


def ingest(db, root):
    fingerprint, run, rows = verify(root)
    with db:
        db.execute('INSERT INTO bundles VALUES (?, ?, ?)',
                   (fingerprint, str(root.resolve()), json.dumps(run)))
        db.executemany('INSERT INTO findings(bundle,data) VALUES (?,?)',
                       ((fingerprint, json.dumps(r)) for r in rows))
    return len(rows)


def timeline(db):
    sql = """SELECT f.id,b.hash,b.path,b.run,f.data,f.bookmark,f.note,f.updated
             FROM findings f JOIN bundles b ON f.bundle=b.hash ORDER BY f.id"""
    items = []
    for number, key, path, meta, raw, mark, note, updated in db.execute(sql):
        run, row = json.loads(meta), json.loads(raw)
        kind = row['classification']
        if row.get('tab_buffer_sha256'):
            event = 'Tab reference (shared across steps)'
        elif kind == 'Deleted':
            event = 'Recycle reference'
        elif kind in ('Modified', 'Earlier copy', 'Missing now'):
            event = 'Snapshot reference'
        else:
            event = 'File reference'
        items.append(dict(case_id=number, manifest_sha256=key, bundle=path,
                          input=run.get('input', ''), status=run.get('status', ''),
                          report_utc=run.get('report_utc', ''), bookmark=bool(mark),
                          note=note, annotation_utc=updated, event=event if row['local_reference_time']
                          else 'Undated', **row))
    return sorted(items, key=lambda r: (not r['local_reference_time'], r['local_reference_time'],
                                        r['case_id']))


def export(items, path):
    if path.suffix not in ('.json', '.csv', '.html'):
        raise ValueError('Choose .json, .csv or .html')
    keys = list(dict.fromkeys(k for row in items for k in row))
    with path.open('x', encoding='utf-8', newline='') as out:
        if path.suffix == '.json':
            json.dump(items, out, ensure_ascii=False, indent=2)
        elif path.suffix == '.csv':
            writer = csv.writer(out)
            writer.writerow(keys)
            for row in items:
                values = [str(row.get(k, '')) for k in keys]
                writer.writerow(["'" + v if v.lstrip().startswith(('=', '+', '-', '@')) else v
                                 for v in values])
        else:
            out.write("""<!doctype html><meta charset=utf-8><title>NoteGhost review</title>
<style>body{font:16px system-ui;max-width:960px;margin:3em auto;padding:1em;color:#182737}
article{border-top:2px solid #167761;break-inside:avoid}dl{display:grid;grid-template-columns:28% 72%}
dt,dd{margin:0;padding:.35em;overflow-wrap:anywhere;white-space:pre-wrap}dt{color:#486379}</style>
<h1>NoteGhost review</h1><p>Imported metadata. Local reference times may span time zones.
Undated entries appear last. Recheck original bundles before relying on this report.</p>""")
            for row in items:
                out.write(f"<article><h2>Finding {row['case_id']}</h2><dl>")
                for k, v in row.items():
                    if v != '':
                        out.write(f'<dt>{html.escape(k)}</dt><dd>{html.escape(str(v))}</dd>')
                out.write('</dl></article>')


def database(path):
    db = sqlite3.connect(path)
    db.executescript("""
    CREATE TABLE IF NOT EXISTS bundles(hash TEXT PRIMARY KEY,path TEXT,run TEXT);
    CREATE TABLE IF NOT EXISTS findings(id INTEGER PRIMARY KEY,bundle TEXT,data TEXT,
        bookmark INTEGER DEFAULT 0,note TEXT DEFAULT '',updated TEXT DEFAULT '');
    """)
    return db


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='command', required=True)
    for name in ('add', 'list', 'annotate', 'export', 'check', 'sign', 'verify-signature'):
        p = commands.add_parser(name)
        if name in ('sign', 'verify-signature'):
            p.add_argument('bundle', type=Path)
            p.add_argument('key', type=Path)
            p.add_argument('signature', type=Path)
            continue
        p.add_argument('case', type=Path)
        if name == 'add':
            p.add_argument('bundle', type=Path)
        if name == 'annotate':
            p.add_argument('id', type=int)
            p.add_argument('note')
            p.add_argument('--bookmark', action=argparse.BooleanOptionalAction, default=None)
        if name == 'export':
            p.add_argument('output', type=Path)
        if name in ('export', 'list'):
            p.add_argument('--bookmarks', action='store_true')
    a = parser.parse_args()
    if a.command in ('sign', 'verify-signature'):
        outside(a.bundle, a.signature)
        fingerprint, _, _ = verify(a.bundle)
        raw = (a.bundle / 'SHA256SUMS.txt').read_bytes()
        if hashlib.sha256(raw).hexdigest() != fingerprint:
            raise ValueError('Manifest changed')
        cmd = ['openssl', 'dgst', '-sha256']
        if a.command == 'sign':
            result = subprocess.run(cmd + ['-sign', str(a.key)], input=raw,
                                    stdout=subprocess.PIPE, check=True)
            with a.signature.open('xb') as out:
                out.write(result.stdout)
        else:
            subprocess.run(cmd + ['-verify', str(a.key), '-signature', str(a.signature)],
                           input=raw, check=True)
        return
    if a.command == 'add':
        outside(a.bundle, a.case)
    elif not a.case.is_file():
        raise ValueError('Case does not exist')
    db = database(a.case)
    if a.command == 'add':
        print(ingest(db, a.bundle), 'findings imported')
    elif a.command == 'check':
        for key, path in db.execute('SELECT hash,path FROM bundles'):
            if verify(Path(path))[0] != key:
                raise ValueError(f'Changed manifest: {path}')
            print(key, 'OK')
    elif a.command == 'annotate':
        with db:
            cur = db.execute('UPDATE findings SET note=?,bookmark=coalesce(?,bookmark),updated=? WHERE id=?',
                             (a.note, a.bookmark, datetime.now(timezone.utc).isoformat(), a.id))
            if cur.rowcount != 1:
                raise ValueError('Unknown finding')
    else:
        items = [r for r in timeline(db) if not a.bookmarks or r['bookmark']]
        if a.command == 'export':
            for (path,) in db.execute('SELECT path FROM bundles'):
                outside(Path(path), a.output)
            export(items, a.output)
        else:
            for row in items:
                print(row['case_id'], '*' if row['bookmark'] else '-', row['local_reference_time'],
                      row['classification'], repr(row['path']), repr(row['note']))


if __name__ == '__main__':
    os.umask(0o077)
    try:
        main()
    except (OSError, ValueError, KeyError, TypeError, sqlite3.Error, subprocess.CalledProcessError,
            csv.Error) as exc:
        sys.exit(f'Review failed: {exc}')
