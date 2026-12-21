"""Reconcile the actual prototype events against the frozen HTML handlers."""
from pathlib import Path
from hashlib import sha256
import json, re

root=Path(__file__).resolve().parents[2]
out=root/'docs/validation/v15-full'
html=(root/'docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html').read_bytes()
assert sha256(html).hexdigest()=='91eb8d73442bffd109037f526344802876eff66f871e9641f8e190553547ac96'
states=[json.loads(s) for s in (out/'prototype/pages.jsonl').read_text().splitlines()]
actions=(Path(__file__).parent/'commands.txt').read_text().splitlines()
assert len(states)==len(actions) and actions[-1]=='q'
extra={p.stem:json.loads(p.read_text()) for p in sorted((out/'extra').glob('*.json'))}
pages=list(dict.fromkeys(re.findall(r"case '([\w-]+)'",html.decode().split("switch(act)")[0])))
assert len(pages)==21 and set(pages)=={v['page'] for v in states+list(extra.values())}
cases={m.group(1):i for i,s in enumerate(html.decode().splitlines(),1) if i>=629 for m in re.finditer("case '([^']+)'",s)}
assert len(cases)==71
log=['# 原型控制項清冊','',
     '每列以 JSONL 的行號定位。前一行是操作前，當行是操作後。錄製包含原型展示控制、條件隱藏節點和頁首導覽，出現在 DOM 不表示按過。change 可能在下一個點擊才送達。第二條走讀 extra 使用具名按鈕和斷言，見 extra.py。','',
     '| 頁面 | DOM 的 data-act 聯集 | 走讀行號或補充紀錄 |','|---|---|---|']
for page in pages:
    rows=[i for i,r in enumerate(states,1) if r['page']==page]
    other=[k for k,v in extra.items() if v['page']==page]
    names=sorted(set(a for r in states+list(extra.values()) if r['page']==page for a in r['actions']))
    log.append(f'| {page} | {" · ".join(names)} | {", ".join(list(map(str,rows))+other)} |')
log+=['','## 實際操作','','| 行 | 前頁 | 事件 | 後頁 |','|---|---|---|---|']
for n,state in enumerate(states[1:],2):
    event='、'.join(f'{kind} {key} {label}' for kind,key,label in state['hits']).replace('|','／').replace('\n',' ')
    if event: log.append(f'| {n} | {states[n-2]["page"]} | {event} | {state["page"]} |')
log+=['','## 原型 switch 的所有分支','','破折號代表第一條走讀未錄到該點擊。角度、提示選項、輸入、返回、主導覽及觸控的其他處理見上表及 HTML 事件註冊。未命中的分支仍須驗證。','',
      '| HTML 行 | 分支 | 第一條走讀點擊行號 |','|---|---|---|']
for name,line in cases.items():
    click=[str(n) for n,r in enumerate(states,1) if any(t=='click' and k==name for t,k,_ in r['hits'])]
    log.append(f'| {line} | {name} | {", ".join(click) or "—"} |')
(out/'CONTROLS.md').write_text('\n'.join(log)+'\n')
print(len(states),'frames',sum(len(row['hits']) for row in states),'events',len(cases),'switch labels',len(pages),'states')
