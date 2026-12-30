"""Inspect the real typed IPC and serialized Gemini body using the offline test binary only."""
from pathlib import Path
import json
import subprocess
import sys

host = subprocess.Popen([str(Path(sys.argv[1]).resolve()), 'v15_answer_browser_fixture',
                         '--ignored', '--nocapture'], text=True, stdin=subprocess.PIPE,
                        stdout=subprocess.PIPE)
def invoke(op, **args):
    data = json.dumps({'command':'v15_core','args':{'request':dict(op=op, **args)}},ensure_ascii=False)
    host.stdin.write(data + '\n')
    host.stdin.flush()
    for line in host.stdout:
        if 'A_BRIDGE_REPLY ' in line:
            reply = json.loads(line.partition('A_BRIDGE_REPLY ')[2])
            assert reply['ok'], (op, reply.get('code'))
            return reply['value']
    raise RuntimeError('fixture stopped')

def save(request):
    handle = invoke('begin_edit', request=request)['handle']
    receipt = invoke('submit', handle=handle, request=request)
    assert receipt['state'] == 'committed_current'
    return {'id':receipt['result_id'], 'revision':receipt['revision']}

def preview(name, pins, expected, independent=False):
    data = invoke('comparison',request=dict(action='dialogue',pins=pins,independent=independent))
    assert data['offline'] and data['round']==1 and data['notes']==[]
    wire = json.loads(data['body'])
    assert 'maxOutputTokens' not in wire['generationConfig']
    sections = json.loads(wire['contents'][0]['parts'][0]['text'].rsplit('\n',1)[1])
    rows = sections['sources']
    assert [s['text'] for s in rows] == expected
    assert [s['alias'] for s in rows] == [s['alias'] for s in data['sources']]
    assert [s['kind'] for s in rows] == ['view' if p['id'].startswith('u_') else 'moment' for p in pins]
    assert [s['pin'] for s in data['sources']] == pins
    n = len(data['body'].encode())
    assert n > 8192
    print('PASS',name,len(pins),n,'UTF-8 bytes, exact full ordered bodies and pins',flush=True)
    invoke('comparison',request=dict(action='cancel',token=data['token']))

try:
    assert invoke('storage_status')['synthetic_only']
    languages = ['合成的一天。', 'A synthetic day. ', '合成した一日。', '日記 English こんにちは 🌱\n']
    pins, texts = [], []
    for i, sample in enumerate(languages):
        for j in range(2):
            text = str(j)+sample*2400+str(j)
            pins.append(save({'kind':'named','title':None,'moment':{'kind':'moment_create','content':text}}))
            texts.append(text)
        preview(('zh','en','ja','mixed')[i],pins[-2:],texts[-2:],True)
    preview('all moments',pins,texts)
    ideas, views = [], []
    for i, sample in enumerate(languages):
        body = str(i)+sample*720
        ideas.append(save({'kind':'u_create','title':None,'body':body,'sources':[
            dict(action='add',source=pins[i]['id'],revision=pins[i]['revision'],role='start')]}))
        views.append(body)
    preview('views only',ideas,views)
    preview('mixed roles',pins+ideas,texts+views)
    export = invoke('inspect')
    assert not export['comparisonAttempts'] and not export['comparisonArchives']
    exported = json.dumps(export,ensure_ascii=False)
    assert all(json.dumps(t,ensure_ascii=False) in exported for t in texts+views)
    print('PASS all saved originals present in export, seven cancellations, zero attempts')
finally:
    host.stdin.write('{"command":"fixture_shutdown"}\n')
    host.stdin.close()
    host.stdout.read()
    assert host.wait() == 0
