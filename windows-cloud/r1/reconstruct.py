"""Restore the tested tree from public Git into an entirely new directory."""
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent
PRODUCT = '6fc57e41281085cf963bebb74cb249d7012aee12'
BRANCH = 'codex/v15-android-core-experience'
FILES = ['ENGINEERING_REPORT.md', 'EVENTS.jsonl', 'WORKFLOW_STATE.json']


def restore(root, sequence):
    root.mkdir()
    def git(*args):
        subprocess.run(['git', *args], cwd=root, check=True)
    git('init', '-q', '-b', BRANCH)
    git('config', 'core.autocrlf', 'false')
    git('config', 'core.longpaths', 'true')
    git('remote', 'add', 'origin', 'https://github.com/mattlin715/life-os.git')
    git('fetch', '-q', '--no-tags', 'origin', PRODUCT)
    git('switch', '-q', '-C', BRANCH, PRODUCT)
    git('fsck', '--full')
    for name in FILES:
        dst = root/'.ai/workflow'/name
        if dst.is_symlink() or not dst.is_file() or dst.stat().st_nlink != 1:
            raise ValueError(name)
        dst.write_bytes((HERE/'formal'/sequence/name).read_bytes())


if __name__ == '__main__':
    restore(Path(sys.argv[1]).resolve(), sys.argv[2] if len(sys.argv)>2 else '14')
