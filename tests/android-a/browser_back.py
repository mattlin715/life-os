"""Actual React controls/history and the exact Kotlin Back expression in sandboxed
Linux Chromium. Read-only IPC responses are inert; no Android/native PASS claim."""
from pathlib import Path
import argparse, functools, hashlib, json, re, threading, traceback
from http.server import ThreadingHTTPServer, SimpleHTTPRequestHandler
from playwright.sync_api import sync_playwright, expect

p=argparse.ArgumentParser()
p.add_argument('--dist',required=True)
p.add_argument('--activity',required=True)
p.add_argument('--evidence-dir',required=True)
a=p.parse_args()
out=Path(a.evidence_dir);out.mkdir(exist_ok=False,parents=True)
dist=Path(a.dist)
server=ThreadingHTTPServer(('127.0.0.1',0),functools.partial(SimpleHTTPRequestHandler,directory=str(dist)))
threading.Thread(target=server.serve_forever,daemon=True).start()
url='http://127.0.0.1:'+str(server.server_address[1])
results=[];page=None;status='FAIL'
try:
    with sync_playwright() as pw:
        browser=pw.chromium.launch(executable_path='/usr/bin/chromium',headless=True,chromium_sandbox=True)
        page=browser.new_page(viewport={'width':412,'height':915})
        page.add_init_script("""window.__backRequests=[];
window.__TAURI_INTERNALS__={invoke:async (command,args)=>{
window.__backRequests.push({command,args});
switch(command){
case 'v15_a_storage_status':return {state:'ready',synthetic_only:true};
case 'v15_a_moment_list':return {items:[],cursor:null};
case 'v15_a_understanding_list':return {ids:[],cursor:null};
case 'v15_a_operation_list':return [];
default:throw new Error('Unexpected command in read-only Back test: '+command);
}}};""")
        page.goto(url)
        expect(page.get_by_role('button',name='寫下片刻',exact=True)).to_be_enabled()
        assert page.evaluate("history.state.__lifeosADepth")==0,'Root entry lacks an explicit navigation depth'
        activity=Path(a.activity).read_text()
        match=re.search(r'private val A_BACK_SCRIPT = """(.*?)"""',activity,re.S)
        assert match,'Actual A Activity Back expression missing'
        script=match.group(1).strip()
        (out/'actual-native-back.js').write_text(script+'\n')
        assert page.evaluate(script)=='root'
        results.append({'case':'root','status':'PASS','scope':'JS root signal only; native background API is device-pending'})
        page.get_by_role('button',name='寫下片刻',exact=True).click()
        page.locator('#a-body').fill('synthetic-back-unsubmitted')
        assert page.evaluate("history.state.__lifeosADepth")==1
        assert page.evaluate(script)=='handled'
        expect(page.get_by_role('button',name='synthetic-back-unsubmitted')).to_be_visible()
        assert page.evaluate("history.state.__lifeosADepth")==0
        page.get_by_role('button',name='synthetic-back-unsubmitted').click()
        expect(page.locator('#a-body')).to_have_value('synthetic-back-unsubmitted')
        assert page.evaluate("history.state.__lifeosADepth")==1
        results.append({'case':'draft-back-resume','status':'PASS','actual_page_controls':True})
        page.get_by_role('button',name='先到這裡',exact=True).click()
        assert page.evaluate("history.state.__lifeosADepth")==2
        assert page.evaluate(script)=='handled'
        expect(page.locator('#a-body')).to_have_value('synthetic-back-unsubmitted')
        assert page.evaluate("history.state.__lifeosADepth")==1
        results.append({'case':'home-with-prior-entry','status':'PASS','detail':'home route is not necessarily the history root'})
        for state in [None,{'page':'home'},{'__lifeosADepth':-1},{'__lifeosADepth':1.5},{'__lifeosADepth':'1'}]:
            page.evaluate('(s)=>history.replaceState(s,"")',state)
            assert page.evaluate(script)=='unavailable'
            expect(page.locator('#a-body')).to_have_value('synthetic-back-unsubmitted')
        results.append({'case':'unknown-history-preserved','status':'PASS','inputs':5})
        calls=page.evaluate('window.__backRequests')
        assert not any(x['command'] in ['v15_a_begin_edit','v15_a_submit','v15_a_acknowledge_operation','v15_a_resolve_pending'] for x in calls)
        (out/'commands.json').write_text(json.dumps(calls,ensure_ascii=False,indent=2)+'\n')
        (out/'final.dom.html').write_text(page.content())
        page.screenshot(path=str(out/'final.png'))
        browser.close();status='PASS'
except Exception:
    (out/'failure.txt').write_text(traceback.format_exc())
    raise
finally:
    server.shutdown()
    (out/'RESULTS.json').write_text(json.dumps({'status':status,'cases':results,'scope':'Linux Chromium sandbox enabled; actual React controls, inert read-only IPC; not Android/engine verification','activity_sha256':hashlib.sha256(Path(a.activity).read_bytes()).hexdigest()},ensure_ascii=False,indent=2)+'\n')
