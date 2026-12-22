"""Actual local packet preview in a disposable profile. The fixture has no transport."""
import json
from pathlib import Path
import subprocess
import sys
from playwright.sync_api import sync_playwright, expect

out=Path(sys.argv[2])
out.mkdir()
url='http://127.0.0.1:4223' if '--ui-only' in sys.argv else 'http://127.0.0.1:4217'
proc=subprocess.Popen([sys.argv[1],'p3_browser_native_fixture','--ignored','--nocapture'],
                      text=True,stdin=subprocess.PIPE,stdout=subprocess.PIPE)
history=[]
previews=[]
external=[]
errors=[]


def call(command,args):
    assert command=='v15_core'
    op=args['request']['op']
    history.append(op)
    assert op not in ('credential','ai_send','ai_save','export')
    proc.stdin.write(json.dumps(dict(command=command,args=args))+'\n')
    proc.stdin.flush()
    for line in proc.stdout:
        if 'A_BRIDGE_REPLY ' in line:
            result=json.loads(line.partition('A_BRIDGE_REPLY ')[2])
            assert result['ok'],result.get('code')
            if op=='ai_preview':
                previews.append(result['value'])
            return result['value']
    raise RuntimeError('stopped')


def invoke(op,**args):
    return call('v15_core',{'request':dict(op=op,**args)})


def seed(title,body):
    request={'kind':'named','title':title,'moment':dict(kind='moment_create',content=body)}
    return invoke('submit',request=request,handle=invoke('begin_edit',request=request)['handle'])


def click(name):
    page.get_by_role('button',name=name,exact=True).click()


try:
    seed('其他片刻','其他片刻不應分享')
    content='在合成會議裡，我提出了要求，對方沒有回應。'
    m=seed('合成會議標題',content)
    with sync_playwright() as pw:
        browser=pw.chromium.launch(executable_path='/usr/bin/chromium',chromium_sandbox=True)
        page=browser.new_page(viewport=dict(width=320,height=720))
        page.on('pageerror', lambda e:errors.append(str(e)))
        page.route('**/*',lambda r:r.continue_() if r.request.url.startswith(url+'/')
                   else (external.append(r.request.url),r.abort()))
        page.expose_function('fixtureCall',call)
        page.add_init_script('window.__TAURI_INTERNALS__={invoke:(c,a)=>window.fixtureCall(c,a||{})}')
        page.goto(url)
        page.locator('button.row').filter(has_text='合成會議標題').click()
        click('陪我想一想')
        page.get_by_text('完整請求與目的地',exact=True).click()
        preview=previews[0]
        assert preview['revision']==m['revision']
        assert preview['purpose']=='question'
        assert preview['sections']==[dict(field='moment',text=content,author='user')]
        raw=preview['body']
        assert all(x not in raw for x in (m['result_id'],m['revision'],'其他片刻','合成會議標題'))
        assert len(raw.encode())<=8192
        sections=json.loads(json.loads(raw)['contents'][0]['parts'][0]['text'])['sections']
        assert sections==preview['sections']
        assert raw in page.locator('main').text_content()
        page.evaluate('document.documentElement.style.fontSize="175%"')
        assert page.evaluate('document.documentElement.scrollWidth<=innerWidth')
        page.screenshot(path=out/'consent.png',full_page=True)
        click('先不分享')
        click('看看另一個角度')
        expect(page.get_by_text('完整請求與目的地',exact=True)).to_be_visible()
        assert len(previews)==2 and previews[-1]['purpose']=='alternate'
        assert preview['token']!=previews[-1]['token']
        click('Life OS')
        page.wait_for_function('document.querySelector("main h1")!==null')
        assert history.count('ai_cancel')==2,history
        if '--ui-only' in sys.argv:
            from reference_choice import exercise
            start=len(history)
            exercise(page,click)
            writes=history[start:]
            assert writes.count('submit')==1 and writes.index('submit')<writes.index('ai_preview')
            assert not {'ai_retain','ai_save','ai_decision','credential'} & set(writes)
            print('offline retention UI only: collapsed, unchecked, cleared on close, self-authored draft only')
        assert not errors and not external,(errors,external)
        doc=invoke('inspect')
        assert doc['attempts']==doc['records']==[]
        print(json.dumps(dict(browser=browser.version,purposes=[v['purpose'] for v in previews],
            cancelled=history.count("ai_cancel"),attempts=0,records=0,external=external,errors=errors)))
        browser.close()
finally:
    proc.stdin.close()
    assert proc.wait(timeout=20)==0
