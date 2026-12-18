"""Offline comparison of the three pinned inputs. Python 3.11+ with SQLite deserialize."""
import hashlib
import io
import json
from pathlib import Path
import re
import sqlite3
import sys
import tarfile
import zipfile

if not __debug__:
    raise RuntimeError("Assertions required")
normal_zip, previous_zip, normal_apk = map(Path, sys.argv[1:])
pkg = 'com.lifeos.review.v15.a'
normal = '659673fb891b8971168f5311dc4df0981bb71893834d120a479f1a3eaf466e83'
diagnostic = '5ea69528e5d4242c3063bf00d68f0da134cf814efdcd816f630f5be43057d0d6'
proof = '19b9e93f9be29a68c25c396d6beddc4b0a6143f31ad0e9a4932b5ecca25434de'
runner = '91c795f3b936a2992cdfb4e76affff4d492d55f60a4d9ecff66ebc618cc1e9d5'


def sha(data):
    return hashlib.sha256(data).hexdigest()


def read_archive(path, digest):
    data = path.read_bytes()
    assert sha(data) == digest
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        files = {n.split('\\')[-1]: archive.read(n) for n in archive.namelist()}
        manifest = json.loads(files['FILE_HASHES.json'])
        assert len(manifest) + 1 == len(files) == len(archive.namelist())
        assert set(files) - {'FILE_HASHES.json'} == {e['path'] for e in manifest}
        for e in manifest:
            b = files[e['path']]
            assert len(b) == e['bytes'] and sha(b) == e['sha256']
    return files


files = read_archive(normal_zip, 'dbdeda70afa0688a04190a32fd992e1b42352be54a69977d7a2a5ab36955eb84')
context = json.loads(files['RUN_CONTEXT.json'])
assert len(files) == 285 and context['prior_exit'] == 255
assert context['prior_zip'] == '44a10be40af7a05ee9ca2ff1d097045965c3113ec23b1e50a49ebf1cb88d7057'
prior = read_archive(previous_zip, context['prior_zip'])
assert json.loads(prior['057-candidate-ui-instrumentation-once.result.json'])['exit'] == 255
with tarfile.open(fileobj=io.BytesIO(prior['058-failure-ui-evidence-tar.stdout'])) as tar:
    previous = {m.name.split('/', 3)[3]: tar.extractfile(m).read() for m in tar if m.isfile()}
assert len(previous) == 94
reference = json.loads(previous['after-ui-FILES.json'])
assert context['old_main'] == diagnostic and context['apk'] == normal
apk = normal_apk.read_bytes()
assert len(apk) == 34732766 and sha(apk) == normal
with zipfile.ZipFile(io.BytesIO(apk)) as z:
    library = sha(z.read('lib/arm64-v8a/liblife_os_lib.so'))
assert library == 'e817e7d900e14fd66be44cdfe7e0815e102fa9a2ab1bcce07ed656f8134af704'


def out(i, suffix='stdout'):
    (data,) = [b for k, b in files.items() if k.startswith(f'{i:03}-') and k.endswith('.' + suffix)]
    return data


owner, server, end = [json.loads(files['PRIVATE_' + n + '.json']) for n in ('OWNER', 'SERVER', 'EXIT')]
assert owner['port'] == server['port'] and server['args'][1] == owner['endpoint']
assert (owner['pid'], owner['birth']) == (end['pid'], end['birth'])
assert not end['already_exited'] and end['exit'] == -1
absent = [17, 26, 36, 45]
serial = json.loads(out(2, 'command.json'))['args'][5]
assert sha(serial.encode()) == server['serial_sha256'] == 'c22e1a96317995c13539ea0fa712a46a8dd34d8908ff762123de97e42b89fc8c'
assert len(re.findall('^' + re.escape(serial) + r'\s+device\s', out(1).decode(), re.M)) == 1
commands = {}
for i in range(1, 70):
    args = json.loads(out(i, 'command.json'))['args']
    r = json.loads(out(i, 'result.json'))
    assert not r['timed_out'] and not r['wrapper_error'] and not out(i, 'stderr')
    assert r['exit'] == (1 if i in absent else 0)
    assert args[:4] == ['-H', '127.0.0.1', '-P', str(owner['port'])]
    if i == 1:
        assert args[4:] == ['devices', '-l']
        continue
    assert args[4:6] == ['-s', serial]
    commands[i] = args[6:]
    if i in absent:
        assert not out(i) and commands[i] == ['shell', 'pidof', pkg]
assert [i for i, a in commands.items() if a[0] == 'install'] == [30]
assert commands[30][:4] == ['install', '-r', '--user', '0']
assert out(30).splitlines()[-1] == b'Success'
assert [i for i, a in commands.items() if a[:3] == ['shell', 'am', 'start']] == [47]
assert commands[47][3:] == ['-W', '--user', '0', '-n', pkg + '/.MainActivity']
assert {'Status: ok', 'LaunchState: COLD', 'Activity: ' + pkg + '/.MainActivity', 'Complete'} <= set(out(47).decode().splitlines())
assert [out(i).strip() for i in (2, 3, 4, 5, 27, 46)] == [b'ASUS_AI2302', b'35', b'arm64-v8a', b'0', b'0', b'0']
assert out(6).count(b'UserInfo{') == out(6).count(b'UserInfo{0:') == 1
assert out(13).strip() == out(34).strip() == b'10246' and out(14).strip() == b'10332'
assert out(15).strip() == out(35).strip() == ('/data/user/0/' + pkg).encode()
for i, expected in [(8, diagnostic), (10, proof), (12, runner), (29, diagnostic), (32, normal), (69, normal)]:
    path = out(i - 1).decode().strip().removeprefix('package:')
    assert commands[i] == ['shell', 'sha256sum', path]
    assert out(i).decode().split() == [expected, path]
assert out(31) == out(68) and b'versionCode=16 ' in out(33) and b'versionName=0.3.15' in out(33)

# Reconcile process lifetime and the kernel's owner before and after the live exports.
for i in (48, 62):
    assert out(i).strip() == b'8025'
    for j in (i + 1, i + 5):
        assert out(j).startswith(b'8025 (') and out(j).rsplit(b')', 1)[1].split()[19] == b'52681787'
    assert re.search(rb'^Uid:(?:\s+10246){4}\s*$', out(i + 2), re.M)
    assert (' 289 -> /data/data/' + pkg + '/v15-a/.v15-a.lock') in out(i + 3).decode()
    assert re.search(rb'^ino:\s+872191\s*$', out(i + 4), re.M)
    assert re.search(rb'FLOCK\s+ADVISORY\s+WRITE 8025 fe:3a:872191 0 EOF', out(i + 4))
assert (0xfe << 8) + 0x3a == 65082
names = ['.v15-a.lock', 'v15-a-fresh.receipt.json', 'v15-a-synthetic.db']
assert set(names) == set(reference)
for i in (18, 37, 54):
    assert out(i).decode().splitlines() == names
    assert out(i + 1) == out(i + 6) == out(19)
    assert out(i + 2) == out(i + 7) == out(20)
    rows = [s.split(',') for s in out(i + 2).decode().splitlines()]
    assert len(rows) == 5
    for row, ino, path in zip(rows[:2], ['767033', '896869'], ['.', 'v15-a']):
        assert row[:5] == ['65082', ino, '10246', '10246', '700'] and row[7:] == ['directory', path]
    for j, name in enumerate(names):
        meta = reference[name]
        data = out(i + 3 + j)
        assert data == previous['after-ui/' + name]
        assert len(data) == meta['bytes'] and sha(data) == meta['sha256']
        assert out(i + 1).decode().splitlines()[j].split() == [sha(data), 'v15-a/' + name]
        row = rows[j + 2]
        assert [meta[k] for k in ('dev', 'inode', 'uid', 'mode', 'nlink')] == [65082, (872191, 509347, 897004)[j], 10246, 0o100600, 1]
        assert row[:7] == ['65082', str(meta['inode']), '10246', '10246', '600', '1', str(len(data))]
        assert row[7:] == ['regular file' if data else 'regular empty file', 'v15-a/' + name]
assert json.loads(out(58))['schema_version'] == 15001
assert context['protected_db'] == sha(out(59))
db = sqlite3.connect(':memory:')
db.deserialize(out(59))
db.execute('PRAGMA trusted_schema=OFF')
db.execute('PRAGMA query_only=ON')
assert db.execute('PRAGMA quick_check').fetchall() == [('ok',)]
assert not db.execute('PRAGMA foreign_key_check').fetchall()
assert db.execute("SELECT count(*) FROM sqlite_schema WHERE type='table'").fetchone() == (29,)
counts = {t: db.execute('SELECT count(*) FROM ' + t).fetchone()[0] for t in
          ('experience_entries', 'a_understanding_heads', 'a_understanding_revisions', 'a_operation_receipts')}
states = dict(db.execute('SELECT state, count(*) FROM a_operation_receipts GROUP BY state'))
db.close()
assert list(counts.values()) == [6, 2, 6, 27] and states == {'committed': 25, 'not_applied': 2}
print(json.dumps(dict(
    input_sha256=sha(normal_zip.read_bytes()), manifest_verified=284, prior_manifest_verified=len(prior)-1,
    adb_commands=69, exit_zero=65, expected_pidof_exit_one=absent, private_server_exit=end,
    diagnostic_sha256=diagnostic, normal_apk_sha256=normal, library_sha256=library, normal_version='0.3.15 (16)',
    install='Success', launch='COLD, Status ok', uid=10246, pid=8025, birth_ticks=52681787,
    lock='two FD 289 observations, FLOCK WRITE 8025 fe:3a:872191 0 EOF',
    byte_identical_to_prior_after_ui=['post-crash', 'normal-prelaunch', 'normal-running'],
    file_identities=reference, quick_check='ok', foreign_key_violations=0, tables=29,
    rows=counts, receipt_states=states, manual_ui='not captured', previous_instrumentation_exit=255
), indent=2))
