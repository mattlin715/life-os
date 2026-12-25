"""Read-only check of the native synthetic bundle. No profile or arbitrary file input."""
from hashlib import sha256
import json
import subprocess
import sys


def digest(obj):
    encoded = json.dumps(obj, sort_keys=True, ensure_ascii=False, separators=(',', ':')).encode()
    return sha256(encoded).hexdigest()


def validate(doc, full=False):
    assert doc['format'] == 'life-os-export' and doc['formatVersion'] == (4 if full else 2)
    assert doc['application']['schemaVersion'] == (15004 if full else 15001)
    if full:
        assert doc['application']['identity'] == 'com.lifeos.review.v15.core'
        assert all('reminder' not in r for r in doc['viewFlags'])
    manifest = doc['manifest']
    assert manifest['contentDigestAlgorithm'] == 'sha256'
    assert manifest['bundleDigest'] == digest(dict(doc, manifest={
        k: v for k, v in manifest.items() if k != 'bundleDigest'
    }))
    assert len(manifest['counts']) == (40 if full else 19)
    for section, count in manifest['counts'].items():
        rows = doc[section]
        assert len(rows) == count == len({r['id'] for r in rows})
        for r in rows:
            assert digest({k: v for k, v in r.items() if k != 'recordDigest'}) == r['recordDigest']


def check():
    commands = [dict(command='fixture_full_export', args=a)
                for a in [{}, {'confirmed': False}, {'confirmed': True}]]
    run = subprocess.run([sys.argv[1], 'v15_month_browser_fixture', '--ignored', '--nocapture'],
                         input=''.join(json.dumps(c)+'\n' for c in commands),
                         capture_output=True, text=True, check=True)
    responses = [json.loads(l.partition('A_BRIDGE_REPLY ')[2])
                 for l in run.stdout.splitlines() if 'A_BRIDGE_REPLY ' in l]
    assert [r['ok'] for r in responses] == [False, False, True]
    doc = responses[-1]['value']
    full = sys.argv[2:] == ["--full"]
    validate(doc,full=full)
    assert '清除後不該找到的字串' not in json.dumps(doc, ensure_ascii=False)
    assert len(doc['sources']) == 25 and len(doc['understandings']) == 12
    deleted, = [r for r in doc['sources'] if r['lifecycle_state']=='deleted']
    assert deleted['current_revision_id'] is None
    purged, = [r for r in doc['sourceRevisions'] if r['contentState']=='purged']
    assert purged['source_id']==deleted['id'] and 'content' not in purged
    assert purged['purge_reason']=='source_deleted' and purged['purged_at']==deleted['updated_at']
    sources = {m['id']: m for m in doc['sourceRevisions']}
    thoughts = {u['id']: u for u in doc['understandingRevisions']}
    current = {m['id']: m['current_revision_id'] for m in doc['sources']}
    edges = []
    for ref in doc['understandingSources']:
        thought = thoughts[ref['understanding_revision_id']]
        assert thought['author'] == 'user'
        if ref['state'] == 'removed':
            assert ref['source_revision_id'] is None and ref['source_id'] is None
            edges.append('removed')
            continue
        then = sources[ref['source_revision_id']]
        assert ref['source_id'] == then['source_id']
        now = sources[current[ref['source_id']]]
        if then != now:
            assert 'ＡＢＣ' in then['content'] and 'ＮＥＷ' in now['content']
            assert now['predecessor_revision_id'] == then['id']
            edges.append('historical')
        else:
            edges.append('current')
    assert [edges.count(k) for k in ('removed', 'historical', 'current')] == [1, 2, 10]
    print(len(doc['manifest']['counts']),'sections and all row digests verified. 24 live moments, 1 deleted source, 12 views.')
    print('13 citations across revisions: 10 current, 2 historical, 1 removed. 2 unconfirmed requests refused.')


if __name__ == '__main__':
    check()
