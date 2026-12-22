"""Isolated UI test. No model, transport, retention command or user data."""
from playwright.sync_api import expect

def exercise(page, click):
    # Exercise the real, transactional display preference before forbidding
    # writes in the isolated AI UI. It must survive a fresh page load.
    click('設定')
    pref=page.get_by_role('checkbox',name='寫理解時展開保留選項')
    expect(pref).to_be_checked()
    pref.click()
    expect(pref).not_to_be_checked(timeout=20000)
    page.reload()
    click('設定')
    expect(pref).not_to_be_checked()
    click('Life OS')
    page.evaluate("""() => {
      const bridge=window.__TAURI_INTERNALS__
      const invoke=bridge.invoke
      window.uiOnly=[]
      bridge.invoke=(c,a)=>{
        const r=a.request
        if(r.op==='ai_send'){
          window.uiOnly.push([r.op,r.confirmed])
          return Promise.resolve({text:'僅供測試的選項',uncertainty:'未連線',citations:[]})
        }
        if(['ai_retain','ai_save','credential','submit'].includes(r.op)){
          window.uiOnly.push([r.op,false])
          return Promise.reject('prohibited')
        }
        return invoke(c,a)
      }
    }""")
    page.locator('button.row').filter(has_text='合成會議標題').click()
    click('看看另一個角度')
    assert page.evaluate('window.uiOnly')==[]
    click('確認合成內容與已授權額度，同意這次送出')
    click('寫下理解，選擇要保留的參考')
    box=page.get_by_role('checkbox',name='我已查看上方的 AI 原文與出處',exact=False)
    expect(box).to_have_count(0)
    click('展開 AI 參考保留選項')
    expect(box).not_to_be_checked()
    box.check()
    expect(page.get_by_role('button',name='保存理解與這一則 AI 參考')).to_be_visible()
    click('收起並取消保留')
    expect(box).to_have_count(0)
    click('展開 AI 參考保留選項')
    expect(box).not_to_be_checked()
    page.get_by_label('我的理解',exact=True).fill('本人合成理解')
    click('只帶我的理解到編輯器')
    expect(page.locator('#a-body')).to_have_value('本人合成理解')
    assert page.evaluate('window.uiOnly')==[['ai_send',True]]
    assert '僅供測試的選項' not in page.locator('main').text_content()
