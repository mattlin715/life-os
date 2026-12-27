"""Offline 15004 failures on the same two selected moments across fresh consents."""
from playwright.sync_api import expect


def check_transport(page, disclose, press, ready, document, tap):
    attempts = {}
    cases = [
        ('failed', '這次的可用額度不足'),
        ('failed', '服務拒絕了這次存取'),
        ('failed', '這次無法使用服務'),
        ('uncertain', '送出結果未知，請勿重送'),
        ('invalid', '這次的回覆未通過檢查'),
        ('invalid', '這次的回覆未通過檢查'),
        ('none', '這次還看不出明確差異'),
        ('rejected', None),
    ]
    dialog = page.locator('dialog[open]')
    for outcome, message in cases:
        disclose()
        press('確認合成內容，查看離線示例')
        if not message:
            press('不符合，不留下')
        ready()
        if message:
            expect(page.locator('#v15-notice-text')).to_contain_text(message)
        doc = document()
        assert '合成未核准內容' not in str(doc)
        expect(page.locator('body')).not_to_contain_text('合成未核准內容')
        current = {a['packet']: a['outcome'] for a in doc['comparisonAttempts']}
        assert len(current) == len(attempts) + 1 == len(doc['comparisonAttempts'])
        assert attempts.items() <= current.items()
        assert next(iter(current.items() - attempts.items()))[1] == outcome
        assert not doc['comparisonArchives'] and not doc['comparisonInputs']
        attempts = current
        print('PASS one consent, one attempt, no archive or input', outcome)

    page.reload()
    tap('settings')
    tap('versions')
    summary = dialog.locator('summary').filter(has_text='審閱與傳送紀錄')
    summary.click()
    rows = summary.locator('..').locator('p')
    for lang, purpose, labels in [
        ('zh-TW', '兩個片刻的差異', ['未取得可用回覆', '結果未知，請勿重送', '回覆未通過檢查', '沒有提出看法', '本人拒絕']),
        ('en', 'Two-moment comparison', ['No usable reply', 'Unknown outcome, do not resend', 'Reply failed validation', 'No hypothesis', 'Rejected by you']),
        ('ja', '二つの出来事の違い', ['利用できる応答なし', '結果不明。再送しないでください', '応答の検証に失敗', '仮説なし', '本人が拒否']),
    ]:
        dialog.get_by_label('出處說明語言').select_option(lang)
        comparisons = rows.filter(has_text=purpose)
        expect(comparisons).to_have_count(len(cases))
        for label, count in zip(labels, [3, 1, 2, 1, 1]):
            expect(comparisons.filter(has_text=label)).to_have_count(count)
        print('PASS distinct service, unknown, invalid, no hypothesis, user rejection labels', lang)
    assert {a['packet']: a['outcome'] for a in document()['comparisonAttempts']} == attempts

    dialog.get_by_label('出處說明語言').select_option('zh-TW')
    def clear(scope):
        return scope.get_by_role('button', name='提前清除此筆紀錄', exact=True)

    unknown = rows.filter(has_text='結果未知，請勿重送')
    rejected = rows.filter(has_text='本人拒絕')
    expect(clear(unknown)).to_have_count(0)
    expect(clear(rows.filter(has_text='兩個片刻的差異'))).to_have_count(7)
    clear(rejected).click()
    expect(clear(rejected)).to_be_disabled()
    clear(rows.filter(has_text='沒有提出看法')).click()
    expect(rejected.get_by_role('button', name='確認清除此筆紀錄')).to_have_count(0)
    for lang, label, confirm in [
        ('en', 'Clear this log entry early', 'Confirm clearing this entry'),
        ('ja', 'この履歴を期限前に消去', 'この履歴の消去を確定'),
    ]:
        dialog.get_by_label('出處說明語言').select_option(lang)
        expect(dialog.get_by_role('button', name=confirm)).to_have_count(0)
        buttons = rows.get_by_role('button', name=label, exact=True)
        expect(buttons).to_have_count(7)
        buttons.first.click()
        expect(dialog.get_by_role('button', name=confirm)).to_have_count(1)
    dialog.get_by_label('出處說明語言').select_option('zh-TW')
    expect(dialog.get_by_role('button', name='確認清除此筆紀錄')).to_have_count(0)
    print('PASS switching entries and languages revokes previous confirmation in zh-TW, en and ja')
    clear(rejected).click()
    press('取消清除')
    assert len(document()['comparisonAttempts']) == len(attempts)
    clear(rejected).click()
    summary.click()
    summary.click()
    expect(dialog.get_by_role('button', name='確認清除此筆紀錄')).to_have_count(0)
    clear(rejected).click()
    press('確認清除此筆紀錄')
    expect(rejected).to_have_count(0, timeout=15000)
    expect(unknown).to_have_count(1)
    after = document()
    assert {a['packet']: a['outcome'] for a in after['comparisonAttempts']} == {
        packet: outcome for packet, outcome in attempts.items() if outcome != 'rejected'}
    assert len(after['sources']) == 2
    print('PASS clear only selected audit after cancellation and collapse, unknown protected')


def check_native_boundary(native):
    """Use the closed native command, bypassing the scripted service responses."""
    def call(op, *, refuse=None, **fields):
        return native('v15_core', {'request': dict(op=op, **fields)}, expect_refusal=refuse)

    before = call('inspect')
    unknown = next(a for a in before['comparisonAttempts'] if a['outcome'] == 'uncertain')
    clear = dict(action='clear_audit', id=unknown['id'], outcome='uncertain',
                 expiry=unknown['expiry'], confirmed=True)
    call('comparison', request=clear, refuse='core_comparison_changed')
    call('comparison', request={**clear, 'outcome':'failed'}, refuse='core_comparison_changed')
    call('comparison', request={**clear, 'all':True}, refuse='core_invalid_command')
    print('PASS unknown audit, forged outcome and unrecognized bulk request refused')
    pins = [dict(id=r['source_id'], revision=r['id'])
            for r in before['sourceRevisions'] if r['is_current']]
    assert len(pins) == 2
    single = call('ai_preview', target=pins[0], intent={'purpose':'question'})
    preview = dict(action='preview', pins=pins, independent=True)
    packet = call('comparison', request=preview)
    assert packet['token'] != single['token']
    call('comparison_send', token=single['token'], confirmed=True, refuse='core_comparison_changed')
    call('ai_cancel', token=single['token'])
    call('comparison_send', token=packet['token'], confirmed=False, refuse='core_confirmation_required')
    print('PASS Phase 3B token and unconfirmed Phase 4 refused')
    for field in ['provider', 'model', 'locale', 'purpose', 'body', 'endpoint', 'epoch', 'reply']:
        override = {field: 'untrusted'}
        call('comparison', request={**preview, **override}, refuse='core_invalid_command')
        call('comparison_send', token=packet['token'], confirmed=True,
             refuse='core_invalid_command', **override)
    print('PASS 16 preview and dispatch overrides refused at closed IPC')
    call('comparison', request=dict(action='cancel', token=packet['token']))
    call('comparison_send', token=packet['token'], confirmed=True, refuse='core_comparison_changed')
    after = call('inspect')
    for key in ('attempts', 'comparisonAttempts', 'comparisonArchives', 'comparisonInputs'):
        assert before[key] == after[key]
    print('PASS cancelled token refused, both histories and stored content unchanged')
