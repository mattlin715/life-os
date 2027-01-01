"""U3, actual frontend and isolated native owner. No provider or device."""
from playwright.sync_api import expect


def check_dialogue(page, tap, press, ready, document, snapshot):
    dialog=page.locator('dialog[open]')
    confirm='確認合成內容，查看離線示例'
    def start():
        tap('observe-selected')
        press('是兩件不同的事，請 AI 一起看')
        expect(dialog).to_contain_text('第 1 輪')
        expect(dialog.locator('[data-share-count]')).to_contain_text('2 個片刻。')
        expect(dialog).to_contain_text('合成散步片刻')
        expect(dialog).to_contain_text('我和朋友在公園聊天')
        expect(dialog).to_contain_text('完整末句')
    def send():
        press(confirm)
        expect(dialog).to_contain_text('哪一個細節值得再確認',timeout=25000)
    def clarify(note):
        dialog.locator('textarea').fill(note)
        press('查看下一輪分享內容')
        expect(dialog).to_contain_text(note)
        expect(dialog).not_to_contain_text('哪一個細節值得再確認')
    # Show the production wording once, with every send explicitly forbidden.
    page.evaluate('''() => {
      const bridge=window.__TAURI_INTERNALS__, original=bridge.invoke;
      bridge.invoke=async(c,a)=>{
        if(a.request.op==='comparison_send') throw Error('no consent');
        const packet=await original(c,a);
        if(a.request.op==='comparison' && packet?.round) packet.offline=false;
        return packet;
      };
      window.revertPreview=()=>{bridge.invoke=original};
    }''')
    start()
    expect(dialog.get_by_role('button',name='確認送出',exact=True)).to_have_count(1)
    press('返回調整')
    ready()
    page.evaluate('revertPreview()')
    assert not document()['comparisonAttempts']
    print('PASS no consent, no attempt')
    # Production error codes at the IPC boundary. Each injected failure consumes
    # exactly one explicit button press and no real service call.
    for code, reason in [
        ('core_dialogue_format','分析欄位不完整'),
        ('core_dialogue_sources','出處數量、來源或類型'),
        ('core_dialogue_quote','逐字找到唯一出處'),
        ('core_output_capacity','生成回覆時達到輸出上限'),
    ]:
        start()
        page.evaluate("""code => {
          const bridge=window.__TAURI_INTERNALS__, original=bridge.invoke;
          window.failedSends=0;
          bridge.invoke=async(c,a)=>{
            if(a.request.op==='comparison_send') {
              window.failedSends++;
              throw Error(code);
            }
            return original(c,a);
          };
          window.restoreTransport=()=>{bridge.invoke=original};
        }""",code)
        press(confirm)
        ready()
        message = page.get_by_text(reason,exact=False)
        expect(message).to_be_visible()
        expect(message).to_contain_text('不必重設金鑰')
        expect(message).not_to_contain_text('調整選取')
        expect(message).to_contain_text('沒有自動重送')
        expect(page.locator('[data-choice-moment] input:checked')).to_have_count(2)
        assert page.evaluate('failedSends') == 1
        page.evaluate('restoreTransport()')
        print('PASS', code, 'specific notice and unchanged selection, no retry')
    start()
    send()
    expect(dialog.get_by_role('button',name='查看下一輪分享內容')).to_be_disabled()
    snapshot('first')
    press('不符合，不留下')
    ready()
    assert document()['comparisonAttempts'][0]['outcome']=='rejected'
    print('PASS reject without retaining observation')
    start()
    send()
    clarify('合成容量測試草稿')
    page.evaluate('''() => {
      const bridge=window.__TAURI_INTERNALS__, original=bridge.invoke;
      window.failedSends=0;
      bridge.invoke=async(c,a)=>{
        if(a.request.op==='comparison_send'){
          window.failedSends++;
          throw Error('core_provider_capacity');
        }
        return original(c,a);
      };
      window.restoreTransport=()=>{bridge.invoke=original};
    }''')
    press(confirm)
    ready()
    expect(page.get_by_text('Gemini 無法一次接收',exact=False)).to_be_visible()
    expect(page.locator('[data-recovery-note] textarea')).to_have_value('合成容量測試草稿')
    expect(page.locator('[data-choice-moment] input:checked')).to_have_count(2)
    assert page.evaluate('failedSends') == 1
    page.evaluate('restoreTransport()')
    print('PASS capacity failure retains picks and note without resend')
    start()
    expect(dialog).not_to_contain_text('合成容量測試草稿')
    send()
    original = '  合成補充甲？合成補充甲？\n同じ  same 🌱  '
    dialog.locator('textarea').fill(original)
    press('查看下一輪分享內容')
    # The IPC preview opens asynchronously. Wait for the node, then compare raw text.
    expect(dialog.locator('p[data-dialogue-note]')).to_have_count(1)
    assert dialog.locator('p[data-dialogue-note]').all_text_contents() == [original]
    expect(dialog).not_to_contain_text('哪一個細節值得再確認')
    expect(dialog).to_contain_text('第 2 輪')
    assert len(document()['comparisonAttempts'])==3
    print('PASS second preview omits prior AI and waits for consent')
    send()
    dialog.locator('summary').filter(has_text='核對原句與這次的補充').click()
    assert dialog.locator('details p[data-dialogue-note]').all_text_contents() == [original]
    expect(dialog).not_to_contain_text('引用原句')
    print('PASS second reading shows exact personal note without model echo')
    expect(dialog.locator('input[type=checkbox]')).not_to_be_checked()
    clarify('合成補充乙')
    expect(dialog).to_contain_text('第 3 輪')
    expect(dialog).not_to_contain_text('合成補充甲')
    snapshot('third')
    send()
    expect(dialog.locator('textarea')).to_have_count(0)
    print('PASS unselected earlier note omitted, no fourth round')
    press('直接寫下我的理解')
    ready()
    editor=page.locator('#v15-meaning-text')
    expect(editor).to_have_value('')
    ref=page.locator('[data-dialogue-reference]')
    ref.locator('summary').click()
    expect(ref).to_contain_text('合成補充乙')
    expect(ref).not_to_contain_text('合成補充甲')
    expect(ref).not_to_contain_text('引用原句')
    expect(ref).to_contain_text('哪一個細節值得再確認')
    editor.fill('自己寫的合成內容')
    snapshot('writing')
    page.evaluate("""() => {Object.defineProperty(document,'hidden',{value:true,configurable:true});
            document.dispatchEvent(new Event('visibilitychange'));delete document.hidden}""")
    expect(ref).to_have_count(0)
    expect(editor).to_have_value('自己寫的合成內容')
    print('PASS writing reference cleared on background, personal draft unchanged')
    doc=document()
    assert len(doc['comparisonAttempts'])==5 and not doc['comparisonArchives']
    assert all(s not in str(doc) for s in ['合成補充甲','合成補充乙','哪一個細節值得再確認'])
    print('PASS no dialogue body in export or adoption')


def check_views(page,tap,press,shown,fold,snap):
    dialog=page.locator('dialog[open]')
    def review():
        tap('observe-selected')
        press('帶著理解，請 AI 一起看')
        expect(dialog).to_contain_text('理解只代表當時的看法')
        expect(dialog).to_contain_text('聽聽彼此的想法')
        expect(dialog).to_contain_text('先說說自己的感覺')
        expect(dialog).not_to_contain_text('合成散步片刻')
    def send():
        press('確認合成內容，查看離線示例')
        expect(dialog).to_contain_text('哪一個細節值得再確認',timeout=25000)
    tap('review-insight')
    shown('review-select')
    expect(page.locator('[data-select]:checked')).to_have_count(0)
    expect(page.locator('[data-select-insight]:checked')).to_have_count(1)
    tap('observe-selected')
    expect(dialog).not_to_contain_text('帶著理解，請 AI 一起看')
    press('返回選取')
    shown('review-select')
    fold('ideas')
    page.locator('[data-choice-insight]').filter(has_text='原先想法').locator('input').check()
    review()
    expect(dialog.locator('[data-share-count]')).to_contain_text('2 份理解。')
    expect(dialog).not_to_contain_text('我先說了想法')
    snap('views')
    send()
    press('先到這裡')
    shown('review-select')
    print('PASS start from insight, two personal views without parent bodies, stop')
    page.locator('[data-choice-moment]').filter(has_text='一起散步').locator('input').check()
    review()
    expect(dialog).to_contain_text('我先說了想法')
    expect(dialog.locator('[data-share-count]')).to_contain_text('1 個片刻、2 份理解。')
    snap('mixed')
    send()
    dialog.locator('textarea').fill('只剩三分鐘')
    press('查看下一輪分享內容')
    expect(dialog).to_contain_text('只剩三分鐘')
    send()
    dialog.locator('input[type=checkbox]').check()
    dialog.locator('textarea').fill('這次例外')
    press('查看下一輪分享內容')
    expect(dialog).to_contain_text('只剩三分鐘')
    expect(dialog).to_contain_text('這次例外')
    expect(dialog.locator('[data-share-count]')).to_contain_text('1 個片刻、2 份理解、2 則本人補充。')
    press('返回選取')
    shown('review-select')
    assert page.evaluate("calls.filter(x=>x==='comparison_send').length")==3
    print('PASS mixed group, explicit prior note, no send after cancellation')
    review()
    send()
    press('更新「原先想法」')
    shown('meaning')
    expect(page.locator('#v15-meaning-text')).to_have_value('先說說自己的感覺')
    expect(page.locator('[data-dialogue-reference]')).to_have_count(1)
    print('PASS update keeps personal text separate from reading')
