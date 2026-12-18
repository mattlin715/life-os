"""Diagnostic/normal production bundles, React controls, frozen IPC spy. Host only."""
import functools
import json
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
import sys
from threading import Thread
from playwright.sync_api import sync_playwright, expect

diagnostic, normal, baseline = map(Path, sys.argv[1:])
fixtures = json.loads(baseline.read_text())
run = 'b1b2-ui-20261217T150001-11111111'
body = 'b1b2-' + run + '-source'
stub = r"""
window.writes=[];
const rows=BASELINE;
let moment;
window.__TAURI_INTERNALS__={};
Object.defineProperty(window.__TAURI_INTERNALS__,'invoke',{value:async(c,a)=>{
  switch(c){
    case 'v15_a_storage_status':return {state:'ready',synthetic_only:true,schema_version:15001,capability:'v15-understanding-a'};
    case 'v15_a_moment_list':return {items:moment?[moment]:[],cursor:null};
    case 'v15_a_understanding_list':return {ids:[],cursor:null};
    case 'v15_a_operation_list':return structuredClone(rows);
    case 'v15_a_moment_get':return moment;
    case 'v15_a_understanding_by_moment':return [];
    case 'v15_a_operation_status':return rows.find(x=>x.view.op_id===a.opId)?.view??{op_id:a.opId,state:'not_found'};
    case 'v15_a_begin_edit':writes.push('begin');return {handle:'h'};
    case 'v15_a_submit':
      writes.push('submit');
      moment={id:'m',revision:'r',content:a.request.content,created_at:'2026-12-17T15:00:01Z'};
      const view={op_id:'own',state:'committed_current',result_id:'m',revision:'r'};
      rows.unshift({kind:'moment_create',view});
      return view;
    case 'v15_a_acknowledge_operation':
      if(a.opId!=='own')throw Error('foreign ACK');
      writes.push('ack');rows.shift();return {closure:'closed'};
    default:throw Error(c);
  }
}});
""".replace('BASELINE',json.dumps(fixtures))
with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path='/usr/bin/chromium',chromium_sandbox=True)
    for directory in [normal,diagnostic]:
        server=ThreadingHTTPServer(('127.0.0.1',0),functools.partial(SimpleHTTPRequestHandler,directory=str(directory)))
        Thread(target=server.serve_forever,daemon=True).start()
        page=browser.new_page()
        page.set_default_timeout(4000)
        page.add_init_script(stub)
        page.goto('http://127.0.0.1:'+str(server.server_port))
        def click(label):
            page.get_by_role("button",name=label,exact=True).click()
        expect(page.get_by_role('button',name='記下片刻',exact=True)).to_be_enabled()
        assert page.evaluate("!!window.__b1") == (directory==diagnostic)
        assert not page.evaluate("Object.getOwnPropertyDescriptor(window.__TAURI_INTERNALS__,'invoke').writable")
        click('確認保存結果（'+str(len(fixtures))+'）')
        rows=page.locator('section.a-operation h2')
        expect(rows).to_have_count(len(fixtures))
        labels=rows.all_text_contents()
        assert all(labels) and labels.count('已保存，之後已有新版')==sum(row['view']['state']=='committed_superseded' for row in fixtures),labels
        assert page.evaluate('writes')==[]
        click('今天')
        if directory==diagnostic:
            click('記下片刻')
            page.locator('#a-body').fill(body)
            click('保存')
            expect(page.get_by_text('這次操作的回覆未能核對',exact=False)).to_be_visible()
            assert page.evaluate('writes')==[]
            page.reload()
            expect(page.get_by_role('button',name='記下片刻',exact=True)).to_be_enabled()
            outcome=page.evaluate("run=>window.__b1.attach(run,[],false)",run)
            assert outcome['armed'] and len(outcome['trace'])>=4
            click('記下片刻')
            page.locator('#a-body').fill(body)
            page.evaluate("window.__b1.gate={command:'v15_a_submit',mode:'holdAfter'}")
            click('保存')
            page.wait_for_function('!!window.__b1.gateResult')
            expect(page.locator('#a-body')).to_be_disabled()
            page.evaluate('window.__b1.release()')
            expect(page.locator('.a-prose')).to_have_text(body)
            click('確認保存結果')
            button=page.get_by_role('button',name='我已核對，完成這次確認',exact=True).first
            for mode in ['rejectBefore','rejectAfter']:
                page.evaluate("mode=>{window.__b1.confirm='own';window.__b1.gate={command:'v15_a_acknowledge_operation',mode}}",mode)
                button.click()
                page.wait_for_function("window.__b1.gate===null && !document.querySelector('nav button').disabled")
                expect(page.get_by_text('結案待確認',exact=False)).to_be_visible()
            click('查回結案狀態')
            expect(page.get_by_text('已查不到這筆確認紀錄',exact=False)).to_be_visible()
            assert page.evaluate('writes')==['begin','submit','ack']
        print(directory, 'frozen IPC; bridge',page.evaluate('!!window.__b1'),'spy writes',page.evaluate('writes'))
        page.close()
        server.shutdown()
    browser.close()
