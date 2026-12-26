"""Fresh 15004, local display languages only. Never persist the request or a ticket."""
from playwright.sync_api import expect
from inspect_export import validate

LABELS = {
    "zh-TW": ("是兩件不同的事，查看分享內容", "只問一個問題", "自己寫一份理解",
              "看看有沒有重複的情境", "看看不同時候的變化", "查看分享內容",
              "這次與 AI 分享的內容", "離線合成查核", "不會傳給 Google", "返回選取", "取消",
              "確認合成內容，查看離線示例", "還不確定的地方", "不符合，不留下", "的本人回答"),
    "en": ("These are separate events. Review sharing", "Ask one question", "Write my own understanding",
           "Look for recurring situations", "Compare different times", "Review sharing",
           "What you’re sharing with AI", "Offline example", "Nothing is sent to Google", "Back to selection", "Cancel",
           "Confirm synthetic content and view offline example", "What remains uncertain", "Reject and discard", "Your answer to moment"),
    "ja": ("別々の出来事です。共有内容を確認", "一つだけ質問する", "自分で理解を書く",
           "繰り返す状況を振り返る", "時期による違いを見る", "共有内容を確認",
           "今回 AI と共有する内容", "オフラインの例", "Google には送信されません", "選択に戻る", "キャンセル",
           "合成データを確認してオフラインの例を見る", "まだわからないこと", "拒否して破棄", "本人の回答"),
}

def exercise(page, out, inspect):
    out.mkdir(parents=True,exist_ok=True)
    page.set_viewport_size({'width':320,'height':680})
    screen=page.locator('#v15-screen')
    dialog=page.locator('dialog[open]')
    def tap(action):
        page.locator(f'[data-act="{action}"]:visible').first.click()
    def button(name):
        return dialog.get_by_role('button',name=name,exact=True)
    def ready():
        page.locator('.phone:not([inert])').wait_for()
    def home():
        page.reload()
        expect(screen).to_have_attribute('data-page','home')
    def doc():
        d=inspect()
        validate(d,full=True)
        return d
    for i, text in enumerate(['會議的第一句。\nSecond line <b>原文</b>', '自分で書いた片刻。']):
        tap('new-moment')
        page.locator('#v15-moment-text').fill(text)
        tap('save-moment')
        expect(screen).to_have_attribute('data-page','recorded')
        if i==0:
            tap('daily-question')
            button('確認合成內容與已授權額度，同意這次送出').click()
            page.locator('#v15-answer').fill('我想先準備好要說的話')
            tap('save-answer')
            expect(screen).to_have_attribute('data-page','answer-saved')
        ready()
        home()
    for idx,(locale,labels) in enumerate(LABELS.items()):
        compare,ask,write,recurrence,change,proceed,title,offline,terms,back,cancel,confirm,unknown,reject,answer = labels
        if idx:
            tap('settings')
            tap('language')
            dialog.get_by_label('片刻與理解的日期格式').select_option(locale)
            button('留下這個設定').click()
            ready()
            home()
        page.evaluate("""() => {
            const bridge=window.__TAURI_INTERNALS__, invoke=bridge.invoke;
            window.sendCount=0;
            bridge.invoke=async (c,a)=>{
                if(a.request.op==='comparison_send') window.sendCount++;
                const value=await invoke(c,a);
                if(a.request.op==='comparison' && value?.token) {
                    if(window.swapRows) value.sources.reverse();
                    window.preview=value;
                }
                return value;
            };
        }""")
        tap('start-review')
        screen.locator('[data-fold=find-moments] > summary').click()
        page.locator('#v15-range-from').fill('2026-11-08')
        tap('apply-range')
        ready()
        choices=screen.locator('[data-choice-moment]')
        expect(choices).to_have_count(3)
        choices.filter(has_text="自分で書いた").locator("input").uncheck()
        for name in ['合成散步片刻','會議的第一句']:
            choices.filter(has_text=name).locator('input').check()

        def review(purpose, count, close=back):
            expect(dialog).to_contain_text(title,timeout=15000)
            expect(dialog).to_contain_text(offline)
            expect(dialog.locator('article')).to_have_count(count)
            expect(dialog.locator('article b')).to_have_count(0)
            detail=dialog.locator('.sharing-details')
            assert not detail.evaluate('n=>n.open')
            detail.locator('summary').click()
            expect(detail).to_contain_text(terms)
            expect(dialog).not_to_contain_text('資料將傳給')
            dialog.locator('details:not(.sharing-details) summary').click()
            assert dialog.evaluate("""(d,purpose)=>{
                const p=window.preview;
                const cards=[...d.querySelectorAll('article p')];
                return p.purpose===purpose && p.offline && d.scrollWidth<=d.clientWidth+1 &&
                    d.querySelector('details:not(.sharing-details) p').textContent===p.body &&
                    cards.length===p.sources.length && p.sources.every((s,i)=>s.body===cards[i].textContent &&
                    d.querySelector('.sharing-details').textContent.includes(s.pin.revision))
                    && !p.body.includes('PRIVATE_EDITOR') && !p.body.includes('離線測試問題')
                    && !p.body.includes('你最在意哪一段');
            }""",purpose)
            expect(button(confirm)).to_be_enabled()
            assert page.evaluate("window.sendCount")==0
            if close:
                button(close).click()
                ready()
            print('PASS exact preview, no implicit send',locale,purpose,count)

        page.evaluate('window.swapRows=true')
        tap('observe-selected')
        button(compare).click()
        ready()
        expect(dialog).to_have_count(0)
        expect(page.locator('#v15-notice-text')).to_contain_text(
            ['請重新核對','Review it again','再確認してください'][idx])
        assert page.evaluate('window.sendCount')==0
        assert len(doc()['comparisonAttempts'])==idx
        page.evaluate('window.swapRows=false')
        print('PASS substituted source order blocked, no attempt',locale)
        for label,purpose in [(compare,'tension_review'),(ask,'perspective_question')]:
            tap('observe-selected')
            button(label).click()
            review(purpose,2)
            expect(screen).to_have_attribute('data-page','review-select')
        third=choices.filter(has_text='自分で書いた').locator('input')
        third.check()
        for label,purpose in [(recurrence,'recurrence_review'),(change,'change_review')]:
            tap('observe-selected')
            button(label).click()
            checks=dialog.get_by_role('checkbox')
            expect(checks).to_have_count(2)
            checks.first.check()
            checks.nth(1).check()
            expect(button(proceed)).to_be_disabled()
            checks.last.check()
            button(proceed).click()
            review(purpose,5,None)
            expect(dialog).to_contain_text(answer)
            button(back).click()
            ready()
        third.uncheck()
        tap('observe-selected')
        button(write).click()
        field=page.locator('#v15-meaning-text')
        field.fill('PRIVATE_EDITOR')
        tap('draft-example')
        review('view_draft',2,cancel)
        expect(field).to_have_value('PRIVATE_EDITOR')
        assert len(doc()['comparisonAttempts'])==idx
        assert page.evaluate('window.sendCount')==0
        home()
        tap('start-review')
        screen.locator('[data-fold=find-moments] > summary').click()
        page.locator('#v15-range-from').fill('2026-11-08')
        tap('apply-range')
        ready()
        choices.filter(has_text="自分で書いた").locator("input").uncheck()
        for name in ['合成散步片刻','會議的第一句']:
            choices.filter(has_text=name).locator('input').check()
        tap('observe-selected')
        button(compare).click()
        button(confirm).click()
        expect(dialog).to_contain_text(unknown,timeout=15000)
        button(reject).click()
        ready()
        d=doc()
        assert len(d['comparisonAttempts'])==idx+1
        assert all(a['outcome']=='rejected' and a['locale']=='zh-TW' for a in d['comparisonAttempts'])
        assert not d['comparisonArchives'] and not d['comparisonInputs']
        print('PASS one explicit decision, unchanged processing locale, no retained reply',locale)
        home()

    # Retain an edited view in one language, then read it, cancel deletion,
    # and delete it in another. A display change must not translate evidence.
    def choose_two():
        tap('start-review')
        screen.locator('[data-fold=find-moments] > summary').click()
        page.locator('#v15-range-from').fill('2026-11-08')
        tap('apply-range')
        ready()
        choices.filter(has_text='自分で書いた').locator('input').uncheck()
        for name in ['合成散步片刻','會議的第一句']:
            choices.filter(has_text=name).locator('input').check()
        tap('observe-selected')

    choose_two()
    button('自分で理解を書く').click()
    field=page.locator('#v15-meaning-text')
    field.fill('編集前の原文')
    tap('draft-example')
    button(LABELS['ja'][11]).click()
    expect(screen.locator('.draft-preview')).to_contain_text('この下書きに置き換えて編集')
    tap('apply-draft')
    expect(field).to_have_value('我想把這些片刻放在一起，再想想自己在意的事。')
    expect(screen).to_contain_text('下書き前の文章に戻す')
    tap('undo-draft')
    ready()
    expect(field).to_have_value('編集前の原文')
    assert not doc()['comparisonAdoptions']
    print('PASS Japanese draft adoption, undo and unchanged author text')
    home()
    choose_two()
    button(LABELS['ja'][0]).click()
    button(LABELS['ja'][11]).click()
    button('自分の言葉に書き換える').click()
    own='両方の状況を覚えておきたい。'
    dialog.locator('textarea').fill(own)
    button('編集した表現を採用して保存').click()
    ready()
    saved=doc()
    assert len(saved['comparisonArchives'])==1
    home()
    tap('settings')
    tap('language')
    dialog.get_by_label('片刻與理解的日期格式').select_option('en')
    button('留下這個設定').click()
    ready()
    home()
    tap('nav-library')
    tap('comparisons')
    expect(dialog).to_contain_text('Edited and accepted by you')
    expect(dialog).to_contain_text(own)
    dialog.get_by_text('Original sources and AI reply',exact=True).click()
    expect(dialog).to_contain_text('Second line <b>原文</b>')
    expect(dialog).to_contain_text('兩次的情境可能有所不同。')
    button('Delete this view').click()
    button('Cancel').click()
    expect(dialog).to_contain_text(own)
    before=doc()
    for name in ['comparisonAttempts','comparisonArchives','comparisonInputs','hypothesisTexts']:
        assert before[name]==saved[name]
    button('Delete this view').click()
    button('Confirm deletion').click()
    expect(dialog).to_contain_text('No saved views yet.')
    final=doc()
    assert not final['comparisonArchives'] and not final['hypotheses']
    assert final['sourceRevisions']==saved['sourceRevisions']
    print('PASS Japanese edited acceptance, English history, unchanged sources, cancel and explicit delete')
