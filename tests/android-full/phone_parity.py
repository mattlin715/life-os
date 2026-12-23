"""Two isolated Chromium pages. Exercise the pinned handoff, replay only its data in
the shipping phone renderer. Native behavior is tested separately in phone_native.py.
No service, provider, widget, remote font or product test hooks.
"""
from hashlib import sha256
import gzip
import json
from pathlib import Path
import sys
from playwright.sync_api import sync_playwright

extra = "--extra" in sys.argv
out = Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
src = Path("src/android-v15-full/v15")
original = Path("docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html").read_bytes()
assert sha256(original).hexdigest() == "91eb8d73442bffd109037f526344802876eff66f871e9641f8e190553547ac96"
# The original is a fragment. Put both phone sections in the same standards-mode viewport.
reference = '<!doctype html><meta charset=utf-8>'+original.decode().replace(
    "  render();\n})();","  window.replay=({state,prefs,folds})=>{stores[scenario]=state;Object.assign(preferences,prefs);render();document.querySelectorAll('.phone details').forEach((el,i)=>el.open=folds[i]);};window.snapshot=()=>({state:S(),prefs:preferences});\n  render();\n})();")
candidate = """<!doctype html><meta charset=utf-8><link rel="stylesheet" href="/phone.css">
<div id="life-os-v15" class="viz-dotted-background"></div>
<script type=module>
import {mountPhone} from '/phone.mjs';
const copy={
  font:'這裡會載入 Google Fonts 字體；不傳送你寫下的文字。設定只保留於這次試走。',
  days:'天數（1–365 天，包含故事當日）',schedule:'這裡只示範首頁與預選範圍，不建立排程或系統通知。日期以故事的 2026/11/28 為準。',
  ai:'AI 服務：這裡使用示例回應，不會送出內容。',draft:'AI 起草的寫法 · 示例',invite:'邀請一次（示範）。',
  settings:'之後在這裡管理服務與 API Key。這版尚未開放，也不收取金鑰。',language:'之後在這裡切換語言。這版先試走繁體中文。',
  selection:'只與 AI 分享勾選的文字，同一項只分享一次。AI 舊回應與小提醒不會加入。',
  share:'按下「一起看看」，讓 AI 陪你看看這次選好的內容。',
  deleteNote:'保留的理解與問答可能仍提到相同內容，不會跟著改寫。若也想移除，請另外修改或刪除。',
  deleteMoment:'已留下的理解、回答與 AI 回應會保留。'
};
window.paint=({state,prefs,folds})=>{
 const old=document.querySelector('#life-os-v15'), root=old.cloneNode(false);
 old.replaceWith(root);
 mountPhone(root,state,prefs,{copy,activate:(b,a)=>a.dispatch(b),today:'2026-11-28',due:()=>true,
    canRetain:e=>!!(e.observation||e.response||e.question)});
 root.querySelectorAll('details').forEach((el,i)=>el.open=folds[i]);
};
</script>"""
base='http://127.0.0.1:4261/'
files={'original':('text/html',reference),'candidate':('text/html',candidate),
       'phone.mjs':('text/javascript',(src/'phone.mjs').read_text()),
       'phone.css':('text/css',(src/'phone.css').read_text())}
# Supply identical, licensed local faces to both pages. The original script,
# phone markup and every original CSS declaration stay intact.
files['fonts.css']=('text/css',(src/'fonts.css').read_text())
for f in (src/'fonts').glob('*.woff2'):
    files['fonts/'+f.name]=('font/woff2',f.read_bytes())
for kind in ('original','candidate'):
    mime,body=files[kind]
    files[kind]=(mime,body.replace('<meta charset=utf-8>', '<meta charset=utf-8><link rel="stylesheet" href="/fonts.css">'))
def serve(route):
    url = route.request.url
    if not url.startswith(base) or url[len(base):] not in files:
        route.abort()
        return
    mime,body=files[url[len(base):]]
    route.fulfill(body=body,content_type=mime if isinstance(body,bytes) else mime+';charset=utf-8')
# Compare the live control properties and layout in addition to pixels, including hidden nodes.
measure="""async () => {
 await document.fonts.ready;
 const phone=document.querySelector('.phone');
 const rect=phone.getBoundingClientRect();
 const properties=['color','backgroundColor','borderTopColor','borderRadius','fontFamily','fontSize',
  'fontWeight','lineHeight','letterSpacing','padding','margin','gap','display','gridTemplateColumns','textAlign'];
 return [phone,...[...phone.querySelectorAll('*')].filter(n=>!n.closest('#v15-map[hidden] *'))].map(n=>{
   const r=n.getBoundingClientRect(),s=getComputedStyle(n);
   return [n.localName,n.dataset.act,n.getAttribute('aria-label'),n.getAttribute('aria-current'),
   n.value,n.checked,n.disabled,n.indeterminate,n.hidden,n.open,n.placeholder,
   n.localName==='textarea'||(n.id==='v15-map'&&n.hidden)?[]:[...n.childNodes].filter(x=>x.nodeType===3).map(x=>x.data.trim()).filter(Boolean),
   r.width,r.height,r.width?r.x-rect.x:0,r.height?r.y-rect.y:0,...properties.map(k=>s[k])];
 });
}"""
all_controls="button:visible,input:visible,textarea:visible,summary:visible,[role=button]:visible"
log=[]
details=[]
errors=[]
seen=set()
def compare(action, capture=None):
    obj=p.evaluate("""()=>({...snapshot(),folds:[...document.querySelectorAll('.phone details')].map(d=>d.open)})""")
    name=obj['state']['page']
    q.evaluate("args=>paint(args)",obj)
    if action=='locate-insight':
        q.locator('[data-act=locate-insight]').first.click()
    for page in (p,q):
        page.evaluate("()=>document.activeElement.blur()")
    a,b=p.evaluate(measure),q.evaluate(measure)
    row=dict(step=len(log)+1,page=name,action=action,nodes=len(a),same=a==b)
    if a!=b:
        first=next((i for i,(x,y) in enumerate(zip(a,b)) if x!=y),-1)
        print('diff',name,action,len(a),len(b),first,[(k,x,y) for k,(x,y) in enumerate(zip(a[first],b[first])) if x!=y][:4],flush=True)
    if not extra and (name not in seen or capture in {'W3deep','W8group','W10preview','W9skip','W2x','W11after'}):
        # Use two unscrolled, unfocused surfaces for rasterization. The measurements
        # above still come from the real interaction, including user input and toggles.
        mirror.evaluate("args=>replay(args)",obj)
        if name not in seen:
            row["widths"]={}
            for width in (320,360,412,430):
                values=[]
                for page in (mirror,q):
                    page.set_viewport_size(dict(width=width,height=844))
                    values.append(page.evaluate(measure))
                row["widths"][str(width)]=values[0]==values[1]
        shots=[]
        for page in (mirror,q):
            # Same short viewport for both full-height captures, so even
            # the shortest views are painted as scrollable pages.
            page.set_viewport_size(dict(width=390,height=400))
            page.evaluate("async()=>{await document.fonts.ready;window.scrollTo(0,0)}")
            rect=page.locator('.phone').bounding_box()
            shots.append(page.screenshot(clip=rect,full_page=True,animations='disabled',caret='hide'))
        for page in (mirror,q):
            page.set_viewport_size(dict(width=390,height=844))
        row.update(frame=capture or name,pixels=shots[0]==shots[1],hashes=[sha256(x).hexdigest() for x in shots])
        if not row['pixels']:print('pixel',name,capture,flush=True)
        if shots:
            for data,kind in zip(shots,['html','view']):
                (out/f"{capture or name}-{kind}.png").write_bytes(data)
    # Keep the per-control evidence so individual copy and CSS can be audited.
    details.append(a if a==b else {'original':a,'candidate':b})
    log.append(row)
    seen.add(name)
    (out/'steps.json').write_text(json.dumps(log,ensure_ascii=False,indent=1)+'\n')
with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path='/usr/bin/chromium',chromium_sandbox=True,args=['--disable-gpu','--disable-lcd-text','--disable-smooth-scrolling','--disable-threaded-scrolling'])
    context=browser.new_context(viewport={'width':390,'height':844},timezone_id='Asia/Taipei')
    context.route('**/*',serve)
    p,q=context.new_page(),context.new_page()
    for page,kind in [(p,'original'),(q,'candidate')]:
        page.set_default_timeout(4500)
        page.on('pageerror',lambda e:errors.append(str(e)))
        page.goto(base+kind)
        page.mouse.move(0,0)
        assert page.evaluate("""async()=>{const a=await Promise.all(['Huninn','LXGW WenKai TC','Noto Sans TC'].map(name=>document.fonts.load('16px "'+name+'"','記下片刻')));return a.every(f=>f.length>0)}""")
    mirror=context.new_page()
    mirror.goto(base+'original')
    mirror.evaluate("()=>document.querySelector('.walk-tools').style.display='none'")
    if extra:
        # Each path starts with fresh original state. Discover the real buttons
        # through their parent disclosure controls, without editing the store.
        paths=[
           'new-moment fill-example pause dismiss-notice resume-composer discard-composer undo-discard discard-composer dismiss-discard',
           'open-moment edit-moment save-moment-edit delete-moment cancel-delete-item',
           'open-moment single-start angle-0 angle-1 angle-2 angle-3 angle-4 save-answer write-understanding draft-example dismiss-draft draft-example apply-draft undo-draft discard-thought',
           'open-moment entry-write fill-example pause resume discard-thought undo-discard',
           'settings review-settings save-settings',
           'open-moment link-insight pause resume-selection view-selected view-selected',
           'nav-insights open-insight edit-understanding cancel-edit review-insight observe-selected explore',
           'nav-insights open-insight action-edit try-0 try-1 try-2 pause resume-action save-action remove-action undo-action',
           'nav-insights open-insight later-moment fill-example save-moment back continue-linked-review',
           'open-moment toggle-record locate-insight',
           'nav-insights open-insight open-reference',
           'story-e nav-library list-search list-clear start-review more-moments apply-range search clear-find',
        ]
        for path in paths:
            p.reload()
            for act in path.split():
                if act.startswith('story-'):
                    p.select_option('#v15-story',act[-1])
                elif act in ['search','list-search']:
                    folder,field=('find-moments','moment-search') if act=='search' else ('list-find-moments','moments-query')
                    fold=p.locator(f'details[data-fold="{folder}"]')
                    if not fold.evaluate('d=>d.open'):
                        fold.locator(':scope > summary').click()
                        compare('SUMMARY · '+folder)
                    p.fill('#v15-'+field,'天空')
                else:
                    selector=f'[data-act="{act}"]'
                    node=p.locator(selector).first
                    if not node.is_visible():
                        ancestors=node.evaluate("""n=>{let folds=[];for(let el=n.parentElement;el;el=el.parentElement)
                            if(el.tagName==='DETAILS'&&!el.open)folds.unshift([...document.querySelectorAll('details')].indexOf(el));
                            return folds}""")
                        for i in ancestors:
                            summary=p.locator('details').nth(i).locator(':scope > summary')
                            name=summary.inner_text()
                            summary.click()
                            compare('SUMMARY · '+name)
                    node.click()
                compare(act)
    else:
        compare('開啟')
        for line in Path('tests/android-full/commands.txt').read_text().splitlines():
            i,_,value=line.partition(' ')
            label=line
            if i=='q':break
            if i=='t':continue
            if i=='s':p.select_option('#v15-story',value)
            elif i=='r':p.reload()
            elif i!='c':
                control=p.locator(all_controls).nth(int(i))
                label=control.evaluate("n=>[n.dataset.act||n.id||n.tagName,n.innerText||n.getAttribute('aria-label')||n.type].join(' · ')")
                if value:
                    control.fill(value)
                    label+=' → '+value
                else: control.click()
            p.wait_for_timeout(45)
            compare(label,value if i=='c' else None)
        p.reload()
        def step(act):
            p.locator('[data-act="'+act+'"]:visible').first.click()
            compare(act)
        for act in ['open-moment','edit-moment','cancel-moment-edit']:
            step(act)
        p.reload()
        for act in ['start-review','observe-selected','explore','fill-example','save-answer','followup','write-understanding','fill-example','save-understanding','back']:
            step(act)
        p.reload()
        step('settings')
        step('appearance')
        for font in ('huninn','noto','wenkai'):
            p.locator(f'[name=v15-font][value={font}]').check()
            for theme in ('sky','dawn','peach','white','black','gray'):
                p.locator(f'[name=v15-theme][value={theme}]').check()
                compare(font+' · '+theme)
    fields=['tag','action','aria-label','aria-current','value','checked','disabled','indeterminate','hidden','open','placeholder','text','width','height','x','y','color','backgroundColor','borderTopColor','borderRadius','fontFamily','fontSize','fontWeight','lineHeight','letterSpacing','padding','margin','gap','display','gridTemplateColumns','textAlign']
    (out/'controls.json.gz').write_bytes(gzip.compress(json.dumps({'fields':fields,'steps':details},ensure_ascii=False).encode(),mtime=0))
    print(browser.version,errors,len(seen),len(log),sum(r['same'] for r in log),sum('pixels'in r for r in log),sum(bool(r.get('pixels')) for r in log))
    browser.close()
assert (len(seen)>=12 if extra else len(seen)==21) and not errors and all(r['same'] and r.get('pixels',True) and all(r.get('widths',{}).values()) for r in log)
