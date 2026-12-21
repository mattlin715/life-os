from playwright.sync_api import sync_playwright,expect
from pathlib import Path
import sys,json,hashlib
root=Path(sys.argv[1]).resolve()
assert hashlib.sha256(root.read_bytes()).hexdigest()=='91eb8d73442bffd109037f526344802876eff66f871e9641f8e190553547ac96'
out=Path(sys.argv[2]);out.mkdir()
with sync_playwright() as pw:
 b=pw.chromium.launch(executable_path='/usr/bin/chromium',chromium_sandbox=True)
 p=b.new_page(viewport=dict(width=390,height=844))
 p.set_default_timeout(3200)
 url='http://127.0.0.1:4219/'
 p.route('**/*',lambda r:r.fulfill(path=root,content_type='text/html; charset=utf-8') if r.request.url==url else r.abort())
 p.goto(url)
 def snap(name):
  p.wait_for_timeout(170)
  data=dict(page=p.locator('[data-page]').first.get_attribute('data-page'),text=p.locator('body').inner_text(),actions=p.locator('[data-act]:visible').evaluate_all('els=>els.map(e=>e.dataset.act)'))
  print(name,data['page'],data['actions'])
  (out/(name+'.json')).write_text(json.dumps(data,ensure_ascii=False,indent=2)+'\n')
  p.screenshot(path=out/(name+'.png'),full_page=True)
 def click(x):
  p.locator('[data-act="'+x+'"]:visible').first.click()
  p.wait_for_timeout(170)
 p.select_option('#v15-story','d')
 click('open-moment')
 p.locator('summary').filter(has_text='管理').last.click()
 click('edit-moment')
 p.fill('#v15-edit-moment-title','合成名稱')
 snap('edit')
 click('cancel-moment-edit')
 click('nav-home')
 click('start-review')
 p.locator('details[data-fold="ideas"] > summary').click()
 for i in range(2):p.locator('[data-fold="ideas"] input[data-select-insight]').nth(i).check()
 p.locator('summary').filter(has_text='分享').first.click()
 snap('batch')
 click('observe-selected')
 snap('observe')
 click('explore')
 p.fill('#v15-answer','已經說明，當時仍然沒有回應。')
 click('save-answer')
 snap('answer')
 click('followup')
 snap('response')
 click('write-understanding')
 assert p.locator('#v15-save-mode option').count()>=3
 p.select_option('#v15-save-mode',index=1)
 text='保留我的句子。'
 p.fill('#v15-meaning-text',text)
 click('draft-example')
 assert p.input_value('#v15-meaning-text')==text
 snap('preview')
 click('dismiss-draft')
 assert p.input_value('#v15-meaning-text')==text
 click('draft-example')
 click('apply-draft')
 assert p.input_value('#v15-meaning-text')!=text
 snap('adopt')
 click('undo-draft')
 assert p.input_value('#v15-meaning-text')==text
 assert p.is_checked('#v15-keep-ai')
 p.uncheck('#v15-keep-ai')
 snap('undo')
 click('save-understanding')
 snap('revised')
 click('back')
 snap('read')
 assert p.locator('[data-page]').first.get_attribute('data-page')=='review-reading'
 b.close()
