"""End-to-end Chromium + native synthetic profile. Only the question reply is an offline fixture."""
import json
from pathlib import Path
import subprocess
import sys
from playwright.sync_api import expect, sync_playwright

out=Path(sys.argv[2])
out.mkdir()
proc=subprocess.Popen([sys.argv[1],'p3_browser_native_fixture','--ignored','--nocapture'],
                      text=True,stdin=subprocess.PIPE,stdout=subprocess.PIPE)
url='http://127.0.0.1:4217'
errors,external,packets=[],[],[]
def bridge(command,args):
    assert command=='v15_core'
    r=args['request']
    op=r['op']
    assert op not in ('credential','export')
    if op=='ai_send':
        assert r['confirmed'] is True
        command,args='fixture_question',r
    proc.stdin.write(json.dumps(dict(command=command,args=args))+'\n')
    proc.stdin.flush()
    for line in proc.stdout:
        if 'A_BRIDGE_REPLY ' in line:
            reply=json.loads(line.partition('A_BRIDGE_REPLY ')[2])
            assert reply['ok'],reply.get('code')
            if op=='ai_preview':
                packets.append(reply['value']['body'])
            return reply['value']
    raise RuntimeError('stopped')

def invoke(op,**fields):
    return bridge('v15_core',dict(request=dict(op=op,**fields)))

def tap(name):
    p.get_by_role('button',name=name,exact=True).click()

def shot(name):
    assert p.evaluate('document.documentElement.scrollWidth<=innerWidth')
    p.screenshot(path=out/(name+'.png'),full_page=True)

def fields(facet,value,other=None):
    tap('新增一項條件')
    p.get_by_role('combobox',name='類別').last.select_option(facet)
    p.get_by_label('一個在意的價值' if other else '情緒',exact=True).last.fill(value)
    if other:
        p.get_by_label('另一個相衝的價值',exact=True).last.fill(other)

try:
    for text in ['合成散步記事','合成其他記事']:
        req=dict(kind='moment_create',content=text)
        invoke('submit',handle=invoke('begin_edit',request=req)['handle'],request=req)
    with sync_playwright() as pw:
        b=pw.chromium.launch(executable_path='/usr/bin/chromium',chromium_sandbox=True)
        p=b.new_page(viewport=dict(width=360,height=760))
        p.on('pageerror',lambda e: errors.append(str(e)))
        p.route('**/*',lambda r:r.continue_() if r.request.url.startswith(url+'/')
                else (external.append(r.request.url),r.abort()))
        p.expose_function('fixtureCall',bridge)
        p.add_init_script('window.__TAURI_INTERNALS__={invoke:(c,a)=>window.fixtureCall(c,a||{})}')
        p.goto(url)
        p.locator('button.row').filter(has_text='合成散步記事').click()
        tap('我的查找條件（選填）')
        fields('emotion','感受甲')
        fields('value_conflict','價值甲','價值乙')
        tap('保存這些查找條件')
        expect(p.get_by_text('已更新這一版的查找條件。')).to_be_visible()
        for action in ['拒絕並清除這版 AI 內容','跳過這個問題','結束對話，清除未存內容']:
            tap('陪我想一想')
            tap('確認合成內容與已授權額度，同意這次送出')
            expect(p.get_by_text('離線測試問題，哪一段值得再看？')).to_be_visible()
            tap(action)
            expect(p.get_by_role('button',name='陪我想一想',exact=True)).to_be_enabled()
            expect(p.get_by_text('離線測試問題，哪一段值得再看？')).to_have_count(0)
        assert len(packets)==3
        assert all(all(x not in body for x in ['感受甲','價值甲','價值乙','合成其他記事']) for body in packets)
        doc=invoke('inspect')
        assert len(doc['attempts'])==3 and not doc['records']
        assert sorted(e['action'] for e in doc['coreDecisions'])==['rejected','skipped']
        assert '離線測試問題' not in json.dumps(doc,ensure_ascii=False)
        assert len(doc['filterTerms'])==2
        assert not any('感受甲' in json.dumps(invoke(op),ensure_ascii=False) for op in ['local','operation_list'])
        p.reload()
        tap('回看')
        tap('選片刻與理解，一起回看')
        p.locator('summary').filter(has_text='按我填過的條件').click()
        fields('emotion','感受甲')
        fields('value_conflict','價值乙','價值甲')
        tap('比對已填條件')
        expect(p.locator('.chosen')).to_have_count(1)
        expect(p.locator('.chosen')).to_contain_text('合成散步記事')
        p.get_by_label('情緒',exact=True).last.fill('不相符')
        tap('比對已填條件')
        expect(p.locator('.chosen')).to_have_count(0)
        tap('清除已填條件篩選')
        expect(p.locator('.chosen')).to_have_count(2)
        tap('Life OS')
        tap('設定')
        tap('查看版本與匯出')
        p.locator('summary').filter(has_text='本人決定與清除紀錄').click()
        for language,label in [('en','Rejected by you'),('ja','本人が拒否'),('zh-TW','本人拒絕')]:
            p.get_by_label('出處說明語言').select_option(language)
            expect(p.get_by_text(label,exact=False)).to_be_visible()
        shot('decisions')
        assert not errors and not external
        print(json.dumps(dict(browser=b.version,offlineQuestions=3,explicitEvents=2,implicitEvents=0,
              tagMatches=[1,0,2],disclosedTags=0,external=external,errors=errors)))
        b.close()
finally:
    proc.stdin.close()
    assert proc.wait(timeout=20)==0
