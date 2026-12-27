from playwright.sync_api import sync_playwright
from pathlib import Path
import csv
with sync_playwright() as p:
 b=p.chromium.launch(executable_path='/usr/bin/chromium',args=['--no-sandbox'])
 page=b.new_page(viewport=dict(width=320,height=680),offline=True)
 errors=[]
 page.on('pageerror', lambda e:errors.append(str(e)))
 page.on('request',lambda req:errors.append('unexpected request') if not req.url.startswith('file:///') else None)
 html=Path("docs/validation/v15-11b-trial/14B.html").read_text();page.set_content(html)
 boxes=page.locator('select')
 assert boxes.count()==18 and page.locator('#key').input_value()=='0'*18
 assert page.evaluate('document.documentElement.scrollWidth')<=320
 for i in range(18): boxes.nth(i).select_option(index=i%4)
 code=page.locator('#key').input_value()
 assert code=='0123'*4+'01'
 with page.expect_download() as d:page.click('#export')
 with d.value.path().open(encoding="utf-8-sig") as f: rows=list(csv.reader(f))
 assert len(rows)==19 and all(len(r)==8 for r in rows) and rows[2][3]=='通過'
 page.goto("about:blank");page.set_content(html)
 assert page.locator('#key').input_value()=='0'*18
 page.locator('#prior').evaluate('e=>e.closest("details").open=true')
 page.fill('#prior',code)
 page.click('#load')
 assert page.locator('#key').input_value()==code
 page.fill('#prior','0'*18)
 page.click('#load')
 assert page.locator('#key').input_value()==code
 assert not errors,errors
 print("320px / 18 pending, 4 states, CSV 18x8, fresh start, resume, overwrite refused, 0 network requests. No human result recorded.")
 b.close()
