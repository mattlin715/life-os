"""Run the unmodified Windows verifier once. Return exact streams using free job logs."""
import base64
import gzip
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

COMMAND = ['powershell', '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', r'.\scripts\verify.ps1']
HERE = Path(__file__).resolve().parent


def emit(name, raw):
    # Verify receipt of every byte on download. Do not use artifact/cache storage.
    if re.search(rb'-----BEGIN [^-]*PRIVATE KEY|(?:gh[pousr]_|github_pat_)[A-Za-z0-9_]{20,}|Bearer [A-Za-z0-9._-]{16,}', raw, re.I):
        raise ValueError('potential secret in verifier stream, refusing to transmit')
    payload = base64.b64encode(gzip.compress(raw, mtime=0)).decode('ascii')
    for i in range(0, len(payload), 3000):
        print('LIFEOS_PART', name, i // 3000, payload[i:i+3000])
    print('LIFEOS_END', name, len(raw), hashlib.sha256(raw).hexdigest(), flush=True)


def main(root):
    if sys.platform != 'win32' or os.environ['PROCESSOR_ARCHITECTURE'] != 'AMD64':
        raise RuntimeError('Windows x64 only')
    check = ['node', str(HERE/'check.mjs'), str(root)]
    subprocess.run(check, check=True, cwd=root)
    tag = {k: os.environ[k] for k in ['GITHUB_RUN_ID','GITHUB_RUN_ATTEMPT','GITHUB_SHA','ImageOS','ImageVersion']}
    print('LIFEOS_START', json.dumps(dict(**tag, command=COMMAND)), flush=True)
    out = root.parent/'canonical-logs'
    out.mkdir()
    with (out/'stdout.log').open('xb') as stdout, (out/'stderr.log').open('xb') as stderr:
        completed = subprocess.run(COMMAND, cwd=root, stdout=stdout, stderr=stderr)
    print('LIFEOS_EXIT', completed.returncode, flush=True)
    post = subprocess.run(check, cwd=root)
    print('LIFEOS_POST', post.returncode, flush=True)
    for name in ['stdout','stderr']:
        emit(name, (out/(name+'.log')).read_bytes())
    return post.returncode or completed.returncode


if __name__ == '__main__':
    sys.exit(main(Path(sys.argv[1]).resolve()))
