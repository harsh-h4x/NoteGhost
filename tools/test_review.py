import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

import review
from partition import extract
from summary import summarize


class Review(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.case = self.root / 'review.db'
        self.bundle = self.root / 'bundle'
        self.bundle.mkdir()
        files = {'run.tsv': b'field\tvalue\nresult_count\t1\n',
                 'findings.tsv': b'id\tpath\tclassification\texport\tlocal_reference_time\n1\t<x>\tSaved\t\t\n'}
        manifest = ''
        for name, data in files.items():
            (self.bundle / name).write_bytes(data)
            manifest += hashlib.sha256(data).hexdigest() + '  ' + name + '\n'
        (self.bundle / 'SHA256SUMS.txt').write_bytes(manifest.encode())

    def cli(self, *args, ok=True):
        result = subprocess.run([sys.executable, review.__file__, *args], capture_output=True)
        self.assertEqual(result.returncode == 0, ok, result.stderr)

    def test_review(self):
        self.cli('add', self.case, self.bundle)
        self.cli('add', self.case, self.bundle, ok=False)
        self.cli('annotate', self.case, '1', '=1+1<script>', '--bookmark')
        for suffix in ('csv', 'html', 'json'):
            self.cli('export', self.case, self.root / ('r.' + suffix), '--bookmarks')
        self.assertTrue(json.loads((self.root / 'r.json').read_text())[0]['bookmark'])
        self.assertEqual(summarize(json.loads((self.root / 'r.json').read_text()))['bookmarked'], 1)
        self.assertIn("'=1+1", (self.root / 'r.csv').read_text())
        self.assertIn('&lt;script&gt;', (self.root / 'r.html').read_text())
        self.cli('check', self.case)
        self.cli('export', self.case, self.bundle / 'r.csv', ok=False)
        (self.bundle / 'run.tsv').write_bytes(b'changed')
        self.cli('check', self.case, ok=False)

    def test_partition(self):
        source, dest = self.root / 'disk.raw', self.root / 'part.img'
        source.write_bytes(b'prefixDATAtrailer')
        result = extract(source, dest, 6, 4)
        self.assertEqual(dest.read_bytes(), b'DATA')
        self.assertEqual(result['partition_sha256'], review.digest(dest))
        with self.assertRaises(FileExistsError):
            extract(source, dest, 6, 4)
        with self.assertRaises(ValueError):
            extract(source, self.root / 'other', 6, 100)

    @unittest.skipUnless(shutil.which('openssl'), 'OpenSSL unavailable')
    def test_detached(self):
        key, pub, sig = [self.root / name for name in ('key', 'pub', 'sig')]
        subprocess.run(['openssl', 'genpkey', '-algorithm', 'EC', '-pkeyopt',
                        'ec_paramgen_curve:P-256', '-out', key], check=True)
        subprocess.run(['openssl', 'pkey', '-in', key, '-pubout', '-out', pub], check=True)
        self.cli('sign', self.bundle, key, sig)
        self.cli('verify-signature', self.bundle, pub, sig)
        sig.write_bytes(b'bad')
        self.cli('verify-signature', self.bundle, pub, sig, ok=False)


if __name__ == '__main__':
    unittest.main()
