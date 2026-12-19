"""Build one disposable validation/34 tree exclusively from public Git objects."""
from collections import Counter
from hashlib import sha256
from pathlib import Path
import io
import json
import subprocess
import sys
import tarfile

BASE = '0e8e464c2a6057ec557f315571f3e9e0c80f550f'
ANDROID = '11cf43bbf6b0b44b0fba7f779ff979f84b681fbb'
PILOT = '0526b2e7fc876c0dd0f5fd9ac09acb5d297b2467'
R3 = '5df116fc8327c184bed057ba0ac54c45d7a5d751'
BRANCH = 'codex/r3-gov-01-governance-candidate'
INDEX = 'docs/validation/android-a-closeout-harness-pilot/'
TAR = 'docs/validation/r3-formal-disposition-20261128/raw-evidence/life-os-r3-formal-disposition-20261128.tar.gz'
PUBLIC = Path(__file__).resolve().parents[1]


def git(root, *args, data=None):
    return subprocess.run(['git', *args], input=data, stdout=subprocess.PIPE, check=True, cwd=root).stdout


def require(value, message):
    if not value:
        raise ValueError(message)


def load_inputs():
    git(PUBLIC, 'merge-base', '--is-ancestor', BASE, ANDROID)
    git(PUBLIC, 'merge-base', '--is-ancestor', ANDROID, PILOT)
    manifest = git(PUBLIC, 'show', PILOT + ':' + INDEX + 'formal25.json')
    require(sha256(manifest).hexdigest() == '6bd6bdb65ae86abc39031f2c6b96005e2d7a5143c6b778a2d03fcd425956a313', 'manifest')
    hashes = json.loads(manifest)
    require(len(hashes) == len({n.lower() for n in hashes}) == 1246, 'path collision')
    changes = json.loads(git(PUBLIC, 'show', PILOT + ':' + INDEX + 'publication.json'))
    archive = git(PUBLIC, 'show', R3 + ':' + TAR)
    require(sha256(archive).hexdigest() == 'b9bc4c871e4ac59dbb0ec42382ccd621680b1a5fcc08b20cec96c6b9c4a7bf99', 'R3 archive')
    inputs, origins, queries = {}, {}, {}
    with tarfile.open(fileobj=io.BytesIO(archive), mode='r:gz') as tar:
        for n in hashes:
            require(not any(c in n for c in '\\:\0\r\n') and all(
                x.lower() not in ('', '.', '..', '.git') for x in n.split('/')), n)
            key = n.rsplit('/', 1)[-1]
            if n.startswith('.ai/workflow/HISTORY/android-pilot-byo-gemini-r1/'):
                member = 'archive/published/android-pilot-byo-gemini-r1/' + key
            elif n.startswith('.ai/workflow/.governance-receipts/'):
                uid = n.split('/')[-2]
                member = ('archive' if uid.startswith('85f42815-') else 'cancellation') + '/receipt/' + uid + '/operation.json'
            elif n == 'docs/validation/r3-disposition-20261128/founder-disposition.json':
                member = key
            elif n in changes:
                queries[n], origins[n] = PILOT + ':' + n, 'pilot'
                continue
            elif n in {'.ai/workflow/' + f for f in ['WORKFLOW_STATE.json','EVENTS.jsonl','ENGINEERING_REPORT.md']}:
                queries[n], origins[n] = PILOT + ':' + INDEX + 'workflow/25/' + key, 'validation25'
                continue
            elif n in {'.ai/workflow/' + f + '.md' for f in ['CURRENT_MISSION','DECISION_REQUIRED','ENGINEERING_PLAN','PRODUCT_REVIEW','SPRINT_REPORT']}:
                queries[n], origins[n] = ANDROID + ':docs/validation/android-a-stage-20261202/official-final/' + key, 'stage'
                continue
            else:
                queries[n], origins[n] = ANDROID + ':' + n, 'android'
                continue
            entry = tar.getmember('r3-formal-disposition-20261128/' + member)
            require(entry.isfile(), n)
            inputs[n], origins[n] = tar.extractfile(entry).read(), 'r3'
    batch = git(PUBLIC, 'cat-file', '--batch', data=('\n'.join(queries.values()) + '\n').encode())
    stream = io.BytesIO(batch)
    for n in queries:
        header = stream.readline().split()
        require(len(header) == 3 and header[1] == b'blob', n)
        inputs[n] = stream.read(int(header[2]))
        require(stream.read(1) == b'\n', n)
    require(not stream.read(), 'extra blob')
    for n, expected in hashes.items():
        require(sha256(inputs[n]).hexdigest() == expected, n)
    counts = Counter(origins.values())
    require(counts == dict(android=1212, r3=17, pilot=9, stage=5, validation25=3), 'source counts')
    print(json.dumps(dict(counts=counts, full_manifest=sha256(manifest).hexdigest(), history_base=BASE)))
    # Each bounded revision must preserve every byte outside its four-file delta.
    previous = PILOT
    for seq, revision, expected, path in [
        (30, '31a81aecf1df770a037eb8ee777ea3b961242889',
         '812af33010bbd7f9f5bd9ecf6c781ab2fc807bfecaef74c7aa9836d27dba0e58', 'scripts/ai-workflow.node-test.mjs'),
        (34, '1fefb9d16b35f58cb885c2d9c854b1dea672d349',
         '1cc0fb318a46bb6ffdad13a615e77e32a6aa5fa16f97a74e35aaafb30757c7e5', 'src-tauri/gen/schemas/capabilities.json'),
    ]:
        git(PUBLIC, 'merge-base', '--is-ancestor', previous, revision)
        revised = git(PUBLIC, 'show', f'{revision}:windows-cloud/validation{seq}.json')
        require(sha256(revised).hexdigest() == expected, 'revision manifest')
        pins = json.loads(revised)
        delta = {path: path}
        for name in ['ENGINEERING_REPORT.md', 'WORKFLOW_STATE.json', 'EVENTS.jsonl']:
            delta['.ai/workflow/' + name] = f'docs/validation/windows-canonical-cloud/formal/{seq}/' + name
        require(set(pins) == set(hashes) and {k for k in pins if pins[k] != hashes[k]} == set(delta), 'unexpected revision')
        for name, source in delta.items():
            content = git(PUBLIC, 'show', revision + ':' + source)
            require(sha256(content).hexdigest() == pins[name], name)
            if name.endswith('EVENTS.jsonl'):
                require(content.startswith(inputs[name]) and len(content.splitlines()) == seq, 'event prefix')
            inputs[name] = content
        previous, hashes = revision, pins
        print(json.dumps(dict(revision=revision, delta=delta, manifest=expected)))
    return inputs


def build(root):
    inputs = load_inputs()
    root.mkdir()  # exclusive, never run on an existing worktree
    git(root, 'init', '-q', '-b', BRANCH)
    for k, v in [('core.autocrlf','false'),('core.eol','lf'),('core.filemode','false'),('core.abbrev','7')]:
        git(root, 'config', '--local', k, v)
    git(root, 'fetch', '-q', '--no-tags', '--no-write-fetch-head', str(PUBLIC), BASE + ':refs/heads/' + BRANCH, '--update-head-ok')
    git(root, 'fsck', '--full', '--no-dangling')
    git(root, 'read-tree', 'HEAD')
    for n, data in inputs.items():
        out = root / n
        out.parent.mkdir(exist_ok=True, parents=True)
        with out.open('xb') as f:
            f.write(data)


if __name__ == '__main__':
    build(Path(sys.argv[1]).resolve())
