"""Offline handoff regressions. No calls to verify.ps1 or to the formal writer."""
import contextlib
import io
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

from decode import decode
from execute import emit, COMMAND
from reconstruct import build, load_inputs, PUBLIC


class Tests(unittest.TestCase):
    def test_approved_command(self):
        self.assertEqual(' '.join(COMMAND), r'powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\verify.ps1')

    def test_raw_stream_and_nonzero_exit(self):
        out = io.StringIO()
        raw = os.urandom(6500) + b'\r\n\x00'
        with contextlib.redirect_stdout(out):
            print('LIFEOS_START {}\nLIFEOS_EXIT 101\nLIFEOS_POST 0')
            emit('stdout',raw)
            emit('stderr',b'')
        rows = out.getvalue().splitlines(True)
        log = ''.join('2026-12-19T00:00:00Z ' + row for row in rows)
        result, streams = decode(log)
        self.assertEqual(result['exit'],101)
        self.assertEqual(streams, {'stdout':raw,'stderr':b''})
        for broken in [log+log,log.replace('stdout 0 ', 'stdout 1 '),log.replace('LIFEOS_EXIT','lost')]:
            with self.assertRaises(ValueError):
                decode(broken)

    def test_refuses_secret_marker(self):
        with self.assertRaises(ValueError):
            emit('stderr', b'Bearer ' + b'x'*30)

    def test_public_inputs(self):
        self.assertEqual(len(load_inputs()),1246)

    def test_disposable_tree_and_rejections(self):
        with tempfile.TemporaryDirectory() as td:
            path = Path(td)/'mirror'
            build(path)
            def check(ok, msg):
                done = subprocess.run(['node', str(PUBLIC/'windows-cloud/check.mjs'), str(path)], capture_output=True)
                print(msg, 'exit', done.returncode)
                if ok:
                    self.assertEqual(done.returncode,0,done.stderr)
                    self.assertEqual(json.loads(done.stdout)['sequence'],25)
                else:
                    self.assertNotEqual(done.returncode,0)
            check(True,'exact mirror')
            with self.assertRaises(FileExistsError):
                build(path)
            script = path/'scripts/verify.ps1'
            alias = Path(td)/'alias'
            os.link(script,alias)
            check(False,'extra hard link in synthetic mirror')
            alias.unlink()
            extra = path/'unexpected'
            extra.write_bytes(b'fixture')
            check(False,'unknown file')
            extra.unlink()
            original = script.read_bytes()
            script.write_bytes(original+b'\r\n')
            check(False,'byte drift')
            script.write_bytes(original)
            subprocess.run(['git','add','--','package.json'],check=True,cwd=path)
            check(False,'staged change')


if __name__ == '__main__':
    unittest.main(verbosity=2)
