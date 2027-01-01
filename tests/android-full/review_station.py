"""Founder 13A engineering walkthrough. Local Playwright page with no listening server.

Pass the extracted Full test binary and Vite android-v15-full dist. Default is a
headless engineering check. Only --interactive opens a screen for the Founder.
No device, external requests, keys, persistent profile or remote API.
"""
import argparse
import json
from pathlib import Path
import subprocess
from time import monotonic
from playwright.sync_api import expect, sync_playwright
from inspect_export import validate

parser = argparse.ArgumentParser()
parser.add_argument('binary', type=Path)
parser.add_argument('dist', type=Path)
parser.add_argument('--interactive', action='store_true')
parser.add_argument("--languages", type=Path, help="15004 disclosure and decisions in three languages")
parser.add_argument("--transport", type=Path, help="offline 15004 response and interruption checks")
parser.add_argument("--draft", type=Path, help="offline multi-source draft adoption")
parser.add_argument("--timeline", type=Path, help="offline 15004 recurrence and change review")
parser.add_argument("--views", type=Path, help="U3 selected views and mixed sources from an insight")
parser.add_argument("--dialogue", type=Path, help="offline U3 manual review and clarification")
parser.add_argument("--comparison", type=Path, help="offline 15004 two-event lifecycle")
parser.add_argument("--classify", type=Path, help="classification placement and explicit label removal")
parser.add_argument("--choice", type=Path, help="single facet, union and hidden tag matches")
parser.add_argument("--tags", type=Path, help="tag selection, answer history and version details")
parser.add_argument('--thoughts', type=Path, help='single-moment answer and followup regressions')
parser.add_argument('--feedback', type=Path, help='13A feedback regressions and screenshots')
parser.add_argument('--direct', type=Path, help='compare built app and HTML without replay')
parser.add_argument('--verify', type=Path, help='additional headless native UI assertions')
args = parser.parse_args()
if sum(bool(v) for v in (args.verify,args.direct,args.interactive,args.feedback,args.thoughts,args.tags,args.choice,args.classify,args.views,args.dialogue,args.comparison,args.timeline,args.draft,args.transport,args.languages))>1:
    parser.error('Headless assertions cannot run during a Founder walkthrough.')
origin = 'http://127.0.0.1:4255/'
files = {'': (args.dist/'index.html').read_bytes()}
for resource in (args.dist/'assets').iterdir():
    if resource.suffix in {'.js', '.css', '.woff2'} and not resource.is_symlink():
        files['assets/'+resource.name] = resource.read_bytes()
assert sum(not name.endswith('.woff2') for name in files) == 5
assert sum(name.endswith('.woff2') for name in files) == 12
worker = subprocess.Popen([str(args.binary.resolve()), 'v15_answer_browser_fixture', '--ignored', '--nocapture'],
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
last, opened = None, 0
denied = []
transport_mode = bool(args.transport)
transport_cases = iter(["quota","denied","redirect","disconnect","invalid","claim","none"])


def native(command, payload, *, expect_refusal=None):
    worker.stdin.write(json.dumps({'command':command, 'args':payload})+'\n')
    worker.stdin.flush()
    for line in worker.stdout:
        if 'A_BRIDGE_REPLY ' in line:
            reply=json.loads(line.partition('A_BRIDGE_REPLY ')[2])
            if expect_refusal is not None:
                assert not reply['ok'] and reply.get('code') == expect_refusal, reply.get('code')
                return
            if not reply['ok']:
                if command == 'fixture_transport' and reply['code'] in {
                    'core_quota', 'core_service_unavailable', 'core_access_refused',
                    'core_transmission_unknown', 'core_comparison_reply_invalid'
                }:
                    raise ValueError(reply['code'])
                raise ValueError('Command refused')
            return reply['value']
    raise RuntimeError('Fixture ended')


u3_mode = bool(args.dialogue or args.views)


def bridge(command, args):
    global last, opened
    if command != 'v15_core':
        raise ValueError('Closed fixture')
    request = args['request']
    op = request['op']
    if op == 'credential':
        raise ValueError('No credentials in the engineering walkthrough')
    if transport_mode and op == 'comparison_send':
        last = None
        scenario = next(transport_cases, None)
        if scenario:
            return native('fixture_transport', {**request, 'scenario':scenario})
    if op == 'ai_send':
        if request.get('confirmed') is not True:
            raise ValueError('Missing confirmation')
        return native('fixture_question', request)
    if op == 'export':
        if (not last or monotonic()-opened>600 or request.get('confirmed') is not True
                or last['manifest']['bundleDigest'] != request.get('digest')
                or last['exportedAt'] != request.get('at')):
            raise ValueError('Stale document')
        current = native('v15_core', {'request':{'op':'inspect'}})
        validate(current, full=True)
        if any(current[k]!=last[k] for k in current if k not in {'manifest','exportedAt'}):
            raise ValueError('Source changed')
        return {'document': last}
    value = native(command, args)
    if op == 'local' and u3_mode:
        assert value['dialogueEnabled']
        # Match the vc27 trial. Legacy P4 comparison remains unavailable.
        value['comparisonEnabled'] = False
    if op == 'inspect':
        validate(value, full=True)
        last, opened = value, monotonic()
    if op in ('submit','ai_decision','ai_save','ai_retain','comparison_send','comparison'):
        last = None
    return value


def serve(route):
    url = route.request.url
    file = url[len(origin):] if url.startswith(origin) else None
    if file not in files:
        denied.append('refused')
        route.abort()
        return
    mime = 'text/html' if not file else 'text/javascript' if file.endswith('.js') else 'font/woff2' if file.endswith('.woff2') else 'text/css'
    route.fulfill(body=files[file], content_type=mime if mime=='font/woff2' else mime+';charset=utf-8',
                  headers={'Cache-Control':'no-store','Content-Security-Policy':"default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src data:; font-src 'self'; connect-src 'none'; form-action 'none'; base-uri 'none'"})


try:
    # Finish synthetic seeding independently of the cold WebView timeout.
    identity = native("v15_core", {"request": {"op": "storage_status"}})
    assert identity["state"] == "ready" and identity["synthetic_only"] is True
    assert identity["schema_version"] == 15004 and identity["contract_id"] == "life-os/android-v15-core/schema-3"
    with sync_playwright() as pw:
        browser = pw.chromium.launch(executable_path='/usr/bin/chromium',chromium_sandbox=True,
                                     headless=not args.interactive, args=['--window-size=540,900'])
        context = browser.new_context(viewport={'width':410,'height':760}, service_workers='block',
                                      accept_downloads=False,timezone_id='Asia/Taipei')
        context.route('**/*', serve)
        page = context.new_page()
        page.expose_function('localFixture',bridge)
        page.add_init_script("""window.__TAURI_INTERNALS__={invoke:async(c,a)=>{
          const result=await window.localFixture(c,a);
          if(a.request.op!=='export')return result;
          const node=document.createElement('dialog');
          const title=document.createElement('h2');title.textContent='合成匯出核對 · 未寫入檔案';
          const close=document.createElement('button');close.textContent='關閉核對文件';
          close.onclick=()=>node.close();
          const text=document.createElement('pre');text.style='white-space:pre-wrap;overflow-wrap:anywhere';
          text.textContent=JSON.stringify(result.document,null,2);
          // The station has no Android document picker. Render only the already
          // confirmed, validated document. Keep the complete payload inspectable.
          const doc=result.document;
          const add=(tag,value)=>{
            const el=document.createElement(tag);
            el.textContent=value;
            node.append(el);
          };
          node.style='width:min(90vw,420px);max-height:88dvh;box-sizing:border-box;overflow-wrap:anywhere;white-space:pre-wrap;border:1px solid #c7d7df;border-radius:20px;padding:20px;line-height:1.6';
          close.style='min-height:44px;border:1px solid #c7d7df;border-radius:9px;background:white;color:#245465;padding:8px 14px;font:inherit';
          node.append(title,close);
          add('p','以下節錄目前的片刻和理解。完整檔案是 JSON，不能用來換機還原。');
          const names=new Map(doc.momentTitles.map(t=>[t.revision,t.title]));
          for(const [label,rows,field] of [
            ['片刻',doc.sourceRevisions,'content'],
            ['理解',doc.understandingRevisions,'body']
          ]){
            const current=rows.filter(r=>r.is_current && r.contentState==='present');
            add('h3',label+' · '+current.length);
            for(const row of current){
              const name=row.title||names.get(row.id);
              if(name && name!==row[field])add('strong',name);
              add('p',row[field]);
            }
          }
          const raw=document.createElement('details');
          const label=document.createElement('summary');
          label.textContent='查看完整 JSON';
          raw.append(label,text);node.append(raw);
          return new Promise(resolve=>{
            node.onclose=()=>{node.remove();resolve({state:'cancelled'});};
            document.body.append(node);node.showModal();
          });
        }};
        document.addEventListener('DOMContentLoaded',()=>{
          const note=document.createElement('aside');
          note.textContent='13A 工程查核 · 僅限合成 · 問題與回應為離線示例 · 無外送或檔案寫入';
          note.style='background:#184656;color:white;padding:8px;text-align:center;font-size:13px';
          document.body.prepend(note);
        });""")
        errors=[]
        page.on('pageerror',lambda e:errors.append(str(e)))
        page.set_default_timeout(10000)
        page.goto(origin)
        expect(page.get_by_text('寫下片刻',exact=True).first).to_be_visible()
        if args.interactive:
            print('13A isolated station ready. No acceptance is recorded.',flush=True)
            while browser.is_connected() and not page.is_closed():
                try:
                    page.wait_for_timeout(1000)
                except Exception:
                    if not page.is_closed():
                        raise
                    break
        elif args.languages:
            from phone_languages import exercise
            exercise(page,args.languages,lambda: native("v15_core",{"request":{"op":"inspect"}}))
            assert not errors and not denied,(errors,denied)
        elif args.transport:
            from phone_comparison import exercise
            exercise(page,args.transport,lambda: native("v15_core",{"request":{"op":"inspect"}}),transport=True)
            from phone_transport import check_native_boundary
            check_native_boundary(native)
            assert not errors and not denied,(errors,denied)
        elif args.draft:
            from phone_draft import exercise
            exercise(page,args.draft,lambda: native("v15_core",{"request":{"op":"inspect"}}))
            assert not errors and not denied,(errors,denied)
        elif args.timeline:
            from phone_timeline import exercise
            exercise(page,args.timeline,lambda: native("v15_core",{"request":{"op":"inspect"}}))
            assert not errors and not denied,(errors,denied)
        elif args.views:
            from phone_feedback import feedback
            feedback(page,args.views,views=True)
        elif args.dialogue:
            from phone_comparison import exercise
            exercise(page,args.dialogue,lambda: native("v15_core",{"request":{"op":"inspect"}}),dialogue=True)
        elif args.comparison:
            from phone_comparison import exercise
            exercise(page,args.comparison,lambda: native("v15_core",{"request":{"op":"inspect"}}))
            assert not errors and not denied,(errors,denied)
        elif args.classify:
            from phone_classify import classify
            classify(page,args.classify,lambda: native("v15_core",{"request":{"op":"inspect"}}))
            assert not errors and not denied,(errors,denied)
        elif args.choice:
            from phone_choice import choice
            choice(page,args.choice)
            assert not errors and not denied,(errors,denied)
        elif args.tags:
            from phone_tags import tags
            tags(page,args.tags,lambda: native("v15_core",{"request":{"op":"inspect"}}))
            assert not errors and not denied,(errors,denied)
        elif args.thoughts:
            from phone_thoughts import thoughts
            thoughts(page,args.thoughts)
            assert not errors and not denied,(errors,denied)
        elif args.feedback:
            from phone_feedback import feedback
            feedback(page,args.feedback)
            assert not errors and not denied,(errors,denied)
        elif args.direct:
            from phone_direct import direct
            direct(browser,page,args.direct)
            assert not errors and not denied,(errors,denied)
        elif args.verify:
            from phone_native import exercise
            try:
                exercise(page, args.verify, lambda: native('v15_core',{'request':{'op':'inspect'}}))
                assert not errors and not denied,(errors,denied)
            except Exception:
                print(errors,page.locator('body').inner_text()[:500])
                raise
        else:
            def tap(label):
                page.get_by_role('button',name=label,exact=True).click()
            page.locator('button[data-act=open-moment]').filter(has_text='合成散步片刻').first.click()
            page.locator('[data-act=single-start]').click()
            tap('確認合成內容與已授權額度，同意這次送出')
            tap('拒絕並清除這版 AI 內容')
            expect(page.get_by_text('已記下拒絕',exact=False)).to_be_visible()
            tap('設定')
            tap('查看版本與匯出')
            tap('確認匯出全部記錄，選擇位置')
            preview=page.get_by_role('dialog').last
            expect(preview.get_by_text('合成散步片刻',exact=True)).to_be_visible()
            expect(preview.locator('pre')).not_to_be_visible()
            preview.get_by_text('查看完整 JSON',exact=True).click()
            expect(preview.locator('pre')).to_be_visible()
            expect(preview).to_contain_text('"coreDecisions"')
            expect(page.get_by_role('dialog').last).not_to_contain_text('離線測試問題')
            tap('關閉核對文件')
            assert not denied and not errors,(errors,denied)
            print('Offline review harness smoke passed. No manual verification or Android file write.')
        if browser.is_connected():
            browser.close()
finally:
    worker.stdin.close()
    assert worker.wait(timeout=20)==0
