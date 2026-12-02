"""Linux Chromium + fresh Rust stdin fixture. Never Android/device evidence.

Requires the environment's existing Playwright and Chromium. The application has
no HTTP/mock storage fallback; only this test injects the Tauri transport shim.
"""
import argparse, json, subprocess, threading, time, urllib.parse
from pathlib import Path
from http.server import ThreadingHTTPServer, BaseHTTPRequestHandler
from playwright.sync_api import sync_playwright, expect

parser=argparse.ArgumentParser();parser.add_argument('--native-command',required=True);parser.add_argument('--base-url',required=True);parser.add_argument('--evidence-dir',required=True);parser.add_argument('--rpc-port',type=int,default=3011);args=parser.parse_args()
out=Path(args.evidence_dir);out.mkdir(parents=True,exist_ok=False)
command=json.loads(Path(args.native_command).read_text());process=subprocess.Popen(command,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,bufsize=1)
lock=threading.Lock();trace=(out/'rpc.jsonl').open('w');raw=(out/'native.stdout.log').open('w');results=[]
def rpc(command,params=None):
    with lock:
        request={'command':command,'args':params or {}};trace.write(json.dumps({'request':request},ensure_ascii=False)+'\n');trace.flush()
        process.stdin.write(json.dumps(request,ensure_ascii=False)+'\n');process.stdin.flush()
        while True:
            line=process.stdout.readline();raw.write(line);raw.flush()
            if not line:raise RuntimeError('native fixture exited; preserve log, do not restart')
            if 'A_BRIDGE_REPLY ' in line:
                response=json.loads(line.partition('A_BRIDGE_REPLY ')[2]);trace.write(json.dumps({'response':response},ensure_ascii=False)+'\n');trace.flush()
                if not response['ok']:raise RuntimeError(response['code'])
                return response['value']
class Handler(BaseHTTPRequestHandler):
    drop_ack=False
    def log_message(self,*unused):pass
    def headers_common(self):
        self.send_header('Access-Control-Allow-Origin',args.base_url.rstrip('/'));self.send_header('Access-Control-Allow-Headers','Content-Type');self.send_header('Access-Control-Allow-Methods','POST, OPTIONS');self.send_header('Cache-Control','no-store')
    def do_OPTIONS(self):self.send_response(204);self.headers_common();self.end_headers()
    def do_POST(self):
        if self.path!='/rpc' or self.headers.get('Origin')!=args.base_url.rstrip('/'):self.send_error(403);return
        try:
            request=json.loads(self.rfile.read(int(self.headers['Content-Length'])))
            value=rpc(request['command'],request.get('args'))
            if request['command']=='v15_a_acknowledge_operation' and Handler.drop_ack:
                Handler.drop_ack=False;self.close_connection=True;return # DELETE committed; deliberately lose only the transport reply
            body=json.dumps({'ok':True,'value':value},ensure_ascii=False).encode()
        except Exception as e:body=json.dumps({'ok':False,'code':str(e)}).encode()
        self.send_response(200);self.headers_common();self.send_header('Content-Type','application/json');self.send_header('Content-Length',str(len(body)));self.end_headers();self.wfile.write(body)
server=ThreadingHTTPServer(('127.0.0.1',args.rpc_port),Handler);thread=threading.Thread(target=server.serve_forever,daemon=True);thread.start()
def record(label,page,status="passed"):
    page.screenshot(path=str(out/(label+'.png')),full_page=True);(out/(label+'.html')).write_text(page.content());(out/(label+'.txt')).write_text(page.locator('body').inner_text());results.append({'case':label,'status':status});print(label,status,flush=True)
try:
    p = sync_playwright().start()
    if True:
        browser=p.chromium.launch(executable_path='/usr/bin/chromium',headless=True,chromium_sandbox=True)
        page=browser.new_page(viewport={'width':393,'height':852},device_scale_factor=1)
        page.set_default_timeout(20000)
        page.add_init_script('''window.__TAURI_INTERNALS__={invoke:async(command,args)=>{const response=await fetch("http://127.0.0.1:%d/rpc",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify({command,args})});const data=await response.json();if(!data.ok)throw new Error(data.code);return data.value;}};'''%args.rpc_port)
        page.on('console',lambda msg:(out/'console.log').open('a').write(msg.type+': '+msg.text+'\n'))
        page.goto(args.base_url,wait_until='networkidle')
        page.get_by_role('button',name='記下片刻',exact=True).click();page.get_by_label('片刻內容',exact=True).fill('合成：會議後，我想把自己的想法說清楚。');page.get_by_role('button',name='保存',exact=True).click()
        expect(page.get_by_role('heading',name='記下的片刻',exact=True)).to_be_visible();record('01-moment-saved',page)
        page.get_by_role('button',name='寫下我的理解',exact=True).click();page.get_by_label('我的理解',exact=True).fill('合成：我可以先整理想法，不急著替自己下結論。');page.get_by_role('button',name='保存',exact=True).click()
        expect(page.get_by_role('heading',name='未命名的理解',exact=True)).to_be_visible();record('02-understanding-saved',page)
        page.get_by_role('button',name='查看目前版本，才能編輯',exact=True).click();page.get_by_role('button',name='修訂我的理解',exact=True).click();record('diagnostic-revision-page',page,'observation_only');(out/'revision-labels.json').write_text(json.dumps(page.locator('label').evaluate_all('(els)=>els.map(e=>({text:e.textContent,html:e.outerHTML}))'),ensure_ascii=False,indent=2));raise RuntimeError('intentional stop after revision label diagnostic');page.get_by_label('我的理解',exact=True).fill('合成：修訂後，我想先問清楚，再決定怎麼回應。');page.get_by_role('button',name='保存',exact=True).click()
        expect(page.locator('.a-prose')).to_have_text('合成：修訂後，我想先問清楚，再決定怎麼回應。');record('03-revision-saved',page)
        page.get_by_role('button',name='查看目前版本，才能編輯',exact=True).click();page.get_by_role('button',name='新增後來的片刻',exact=True).click();page.get_by_label('片刻內容',exact=True).fill('合成：後來我真的問了對方，也保留了自己的選擇。');page.get_by_role('button',name='保存',exact=True).click()
        expect(page.get_by_role('button',name='回到新增片刻時的理解版本',exact=True)).to_be_visible();page.get_by_role('button',name='回到新增片刻時的理解版本',exact=True).click();expect(page.locator('.a-prose')).to_have_text('合成：修訂後，我想先問清楚，再決定怎麼回應。');record('04-followup-exact-target',page)
        page.reload(wait_until='networkidle');page.get_by_role('button',name='我的理解',exact=True).click();page.get_by_role('button',name='未命名的理解',exact=True).click();expect(page.locator('.a-prose')).to_have_text('合成：修訂後，我想先問清楚，再決定怎麼回應。');record('05-renderer-reload-native-readback',page)
        page.get_by_text('這份理解的出處',exact=True).click();page.get_by_role('button',name='查看當時版本',exact=True).click();page.get_by_role('button',name='刪除片刻…',exact=True).click();expect(page.get_by_role('heading',name='先確認刪除影響',exact=True)).to_be_visible();record('06-delete-impact',page)
        page.get_by_role('button',name='確認刪除',exact=True).click();page.get_by_role('button',name='我的理解',exact=True).click();page.get_by_role('button',name='未命名的理解',exact=True).click();page.get_by_text('這份理解的出處',exact=True).click();expect(page.get_by_text('這個片刻已移除',exact=False)).to_be_visible();record('07-source-removed-own-view-retained',page)
        page.get_by_role('button',name='修訂我的理解',exact=True).click();record('diagnostic-revision-page',page,'observation_only');(out/'revision-labels.json').write_text(json.dumps(page.locator('label').evaluate_all('(els)=>els.map(e=>({text:e.textContent,html:e.outerHTML}))'),ensure_ascii=False,indent=2));raise RuntimeError('intentional stop after revision label diagnostic');page.get_by_label('我的理解',exact=True).fill('合成：來源已移除，我仍能修訂自己的理解。');page.get_by_role('button',name='保存',exact=True).click();expect(page.locator('.a-prose')).to_have_text('合成：來源已移除，我仍能修訂自己的理解。');record('08-all-removed-revision',page)
        page.get_by_role('button',name='確認保存結果',exact=True).click();finish=page.get_by_role('button',name='我已核對，完成這次確認',exact=True);finish.first.click();expect(page.get_by_text('這次確認已完成；原保存結果不變。',exact=True)).to_be_visible();record('09-explicit-terminal-close',page)
        Handler.drop_ack=True;finish.first.click();expect(page.get_by_text('結案待確認；不先宣稱已完成。',exact=True)).to_be_visible();page.get_by_role('button',name='查回結案狀態',exact=True).first.click();expect(page.get_by_text('已查不到這筆確認紀錄；不能據此判定原內容未保存，也不會重建或重送。',exact=True)).to_be_visible();record('10-committed-delete-lost-closure-reply',page)
        page.get_by_role('button',name='今天',exact=True).click();page.get_by_role('button',name='記下片刻',exact=True).click();page.get_by_label('片刻內容',exact=True).fill('合成：只留在記憶體的草稿。');page.get_by_role('button',name='先放著，回到今天',exact=True).click();page.get_by_role('button',name='繼續未保存的草稿',exact=True).click();expect(page.get_by_label('片刻內容',exact=True)).to_have_value('合成：只留在記憶體的草稿。');page.reload(wait_until='networkidle');expect(page.get_by_role('button',name='繼續未保存的草稿',exact=True)).to_have_count(0);record('11-draft-ram-only',page)
        # Fill capacity only through the real fixed native API, never raw SQL.
        while len(rpc('v15_a_operation_list'))<64:
            request={'kind':'moment_create','content':'合成容量樣本，並非真實資料。'};h=rpc('v15_a_begin_edit',{'request':request});rpc('v15_a_submit',{'handle':h['handle'],'request':request})
        page.get_by_role('button',name='今天',exact=True).click();expect(page.get_by_text('已有 64 筆待確認的操作。先核對並完成其中一筆，再新增內容。',exact=True)).to_be_visible();expect(page.get_by_role('button',name='記下片刻',exact=True)).to_be_disabled();record('12-capacity-blocks-new-intent',page)
        page.get_by_role('button',name='確認保存結果（64）',exact=True).click();page.get_by_role('button',name='我已核對，完成這次確認',exact=True).first.click();page.get_by_role('button',name='今天',exact=True).click();expect(page.get_by_role('button',name='記下片刻',exact=True)).to_be_enabled();record('13-terminal-close-releases-capacity',page)
        assert page.evaluate('localStorage.length')==0
        browser.close()
except BaseException as error:
    results.append({'case':'execution','status':'failed','error':repr(error)})
    try:
        if 'page' in locals():record('failure-observation',page,'observation_only')
    except Exception:pass
    raise
finally:
    if 'p' in locals(): p.stop()
    server.shutdown();server.server_close()
    try:
        process.stdin.write(json.dumps({'command':'fixture_shutdown'})+'\n');process.stdin.flush();process.stdin.close()
        for line in process.stdout:raw.write(line)
        code=process.wait(timeout=15)
    except Exception:
        process.terminate();code=process.wait(timeout=15)
    raw.close();trace.close();(out/'RESULTS.json').write_text(json.dumps({'platform':'Linux Chromium sandbox enabled, viewport 393x852; real Rust Api + SQLite synthetic stdin fixture; NOT Android IPC/device','native_exit':code,'cases':results},ensure_ascii=False,indent=2)+'\n')
