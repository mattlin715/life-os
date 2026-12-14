"""Read-only audit of published evidence bytes. No device, workflow or test runner."""
from pathlib import Path
import collections
import hashlib
import json
import re
import sqlite3
import sys

root = Path(sys.argv[1] if len(sys.argv) > 1 else '.').resolve()
sha = lambda data: hashlib.sha256(data).hexdigest()

def read_json(path):
    return json.loads((root / path).read_text(encoding='utf-8-sig'))

def require(value, message):
    if not value:
        raise RuntimeError(message)

mapping = read_json('ORIGINAL_MEMBER_HASHES_AND_PUBLICATION_MAP.json')
for entry in mapping:
    data = (root / entry['published_path']).read_bytes()
    require(len(data) == entry['published_bytes'], 'Published byte count mismatch')
    require(sha(data) == entry['published_sha256'], 'Published member hash mismatch')
    if entry['kind'] == 'byte-exact':
        require(sha(data) == entry['original_sha256'], 'Original hash mismatch')

ledger = read_json('COMMAND_RESULTS.json')
require(collections.Counter(row['exit'] for row in ledger) == {0: 116, 1: 3}, 'Exit count mismatch')
require(collections.Counter(row['archive'] for row in ledger) == {'first-init': 85, 'phase04': 9, 'phase05': 25}, 'Command count mismatch')
require(all(not row['timed_out'] and not row['wrapper_error'] for row in ledger), 'Unexpected timeout or wrapper error')
phase04 = root / 'device/phase04/04-save-cold-reopen'
stop = json.loads((phase04 / 'STOP.json').read_text(encoding='utf-8-sig'))
require(stop['force_stop_attempted'] is False and stop['cold_start_attempted'] is False, 'Phase04 action mismatch')

initial = root / 'device/first-init/life-os-fresh-20261215-015206-232/03b-readonly-native-snapshot'
current = root / 'device/phase05/05-readonly-after-process-change'
table_names = list(read_json('analysis/received-phase05/DB_AND_NATIVE_ANALYSIS.json')['business_table_counts'])
expected_nonzero = {
    'a_operation_receipts': 2, 'a_understanding_heads': 1,
    'a_understanding_revision_content': 1, 'a_understanding_revision_sources': 1,
    'a_understanding_revisions': 1, 'experience_entries': 1, 'provenance_records': 1,
    'source_heads': 1, 'source_revision_content': 1, 'source_revision_provenance': 1,
    'source_revisions': 1,
}
db_results = []
for path, expected_hash, is_initial in [
    (initial / 'fresh-before-save.db', 'eae6052645e29f1d2982a30f174acd212aadf574b961ccf5e51c1e6869c3e4bc', True),
    (current / 'current-saved.db', 'c89f88a5cb5be2564ca86f7a847961fd90340da2d9d942967353da5de8d42f3f', False),
]:
    before = sha(path.read_bytes())
    require(before == expected_hash, 'DB hash mismatch')
    connection = sqlite3.connect(path.as_uri() + '?mode=ro&immutable=1', uri=True)
    connection.row_factory = sqlite3.Row
    connection.execute('PRAGMA query_only=ON')
    require(connection.execute('PRAGMA user_version').fetchone()[0] == 15001, 'Schema version mismatch')
    require([row[0] for row in connection.execute('PRAGMA integrity_check')] == ['ok'], 'DB integrity failed')
    require(list(connection.execute('PRAGMA foreign_key_check')) == [], 'FK violation')
    counts = {table: connection.execute('SELECT COUNT(*) FROM "' + table + '"').fetchone()[0] for table in table_names}
    nonzero = {key: value for key, value in counts.items() if value}
    require(nonzero == ({} if is_initial else expected_nonzero), 'Unexpected business rows')
    objects = list(connection.execute("SELECT type,name,sql FROM sqlite_master WHERE type IN ('table','index','trigger') AND name NOT LIKE 'sqlite_%' AND sql IS NOT NULL ORDER BY type,name"))
    framed = ''
    for obj in objects:
        sql = '\n'.join(line.rstrip() for line in obj['sql'].replace('\r\n', '\n').strip().split('\n'))
        framed += obj['type'] + '\0' + obj['name'] + '\0' + sha(sql.encode()) + '\n'
    require(len(objects) == 128 and sha(framed.encode()) == 'a8d383bfd708933a0f980a2bc6351feb80228e6d5180cd2680b027965151ae20', 'Schema object manifest mismatch')
    if not is_initial:
        moment = connection.execute('SELECT content FROM experience_entries').fetchone()[0]
        understanding = connection.execute('SELECT title,body FROM a_understanding_revision_content').fetchone()
        require(moment == '合成測試片刻：fresh-20261215', 'Moment mismatch')
        require(tuple(understanding) == ('合成理解', '這是乾淨初始化後的合成測試。'), 'Understanding mismatch')
        source = connection.execute('SELECT * FROM a_understanding_revision_sources').fetchone()
        head = connection.execute('SELECT * FROM source_heads').fetchone()
        require(source['ordinal'] == 1 and source['role'] == 'start' and source['state'] == 'bound', 'Source role mismatch')
        require(source['source_id'] == head['id'] and source['source_revision_id'] == head['current_revision_id'], 'Exact source revision mismatch')
        ops = list(connection.execute('SELECT * FROM a_operation_receipts'))
        require({row['kind'] for row in ops} == {'moment_create', 'u_create'} and all(row['state'] == 'committed' and row['result_removed'] == 0 for row in ops), 'Receipt mismatch')
    connection.close()
    require(sha(path.read_bytes()) == before, 'Analysis changed DB')
    db_results.append({'path': str(path.relative_to(root)), 'sha256': before, 'business_tables': len(counts), 'integrity': 'ok', 'FK_violations': 0})

receipt_hash = '1b9aaba2b45934a1145f9782fd1cb6673a306bfbc49401b71f3abef620fa84c1'
require(sha((initial / 'fresh-before-save.receipt.json').read_bytes()) == receipt_hash == sha((current / 'current-saved.receipt.json').read_bytes()), 'Fresh receipt changed')
for prefix in ['current-owner', 'current-owner-confirm']:
    require((current / (prefix + '-pid.stdout')).read_text().strip() == '32337', 'PID mismatch')
    text = (current / (prefix + '-stat.stdout')).read_text().strip()
    require(text[text.rindex(')') + 1:].split()[19] == '18917112', 'Birth ticks mismatch')
    info = (current / (prefix + '-fdinfo-261.stdout')).read_text()
    require(re.search(r'^lock:\s+\d+:\s+FLOCK\s+ADVISORY\s+WRITE\s+32337\s+fe:3a:872191\s+0\s+EOF\s*$', info, re.M) is not None, 'Kernel lock mismatch')
for topic in ['names', 'identities', 'hashes']:
    require((current / ('current-saved-' + topic + '-before.stdout')).read_bytes() == (current / ('current-saved-' + topic + '-after.stdout')).read_bytes(), 'Unstable capture')

manifest_checks = 0
manifest = root / 'SHA256SUMS'
if manifest.exists():
    for line in manifest.read_text(encoding='utf-8-sig').splitlines():
        digest, name = line.split('  ', 1)
        require(sha((root / name).read_bytes()) == digest, 'Package manifest mismatch: ' + name)
        manifest_checks += 1
print(json.dumps({'scope': 'published evidence consistency only; not a device retest or complete P0 PASS', 'mapped_source_files': len(mapping), 'byte_exact': sum(row['kind'] == 'byte-exact' for row in mapping), 'derived': sum(row['kind'] == 'derived' for row in mapping), 'native_command_records': len(ledger), 'actual_exit_counts': {str(key): value for key, value in collections.Counter(row['exit'] for row in ledger).items()}, 'db_results': db_results, 'package_manifest_checks': manifest_checks, 'device_operations': 0, 'workflow_operations': 0}, ensure_ascii=False, indent=2))
