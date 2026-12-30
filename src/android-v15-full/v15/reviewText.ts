// Display language only. Never localize native identifiers, user text, the
// request, the reply, or a stored quotation.
type Labels = readonly [string, string, string];
// Only show fixed, reviewed reasons. Never display service messages or the rejected content.
const unused = (zh: string, en: string, ja: string): Labels => [
  zh + "這次未採用，也沒有自動重送。不必重設金鑰，請先核對傳送紀錄與用量。",
  en + " Reply unused. No automatic retry. Keep your key and check history and usage.",
  ja + "応答は採用せず、自動再送もしていません。キーの再設定は不要です。送信履歴と使用量を確認してください。",
];
const labels = {
  language: [
    "日期與一起回看的語言",
    "Dates and review language",
    "日付と振り返りの言語",
  ],
  scope: [
    "切換日期格式和一起回看的分享與決定說明。其他介面及 AI 指令維持繁體中文，原文不翻譯。",
    "Changes date formats and the sharing and decision screens for reviewing together. The rest of the interface and AI instructions stay in Traditional Chinese. Original text is never translated.",
    "日付の形式と振り返りの共有・判断画面を切り替えます。他の画面と AI への指示は繁体字中国語のままです。原文は翻訳しません。",
  ],
  back: ["返回選取", "Back to selection", "選択に戻る"],
  cancel: ["取消", "Cancel", "キャンセル"],
  previous: ["上一頁", "Back", "戻る"],
  selection: [
    "這次一起看的內容",
    "Selected for this review",
    "今回一緒に振り返る内容",
  ],
  compareHint: [
    "這是兩件不同的事嗎？可以先看看原話，再決定是否比較。",
    "Are these two separate events? Read your words before deciding to compare.",
    "別々の出来事ですか？原文を読んでから比較するか決められます。",
  ],
  askHint: [
    "可以帶著這次的選取問一個問題。理解只代表你的看法，不算另一件事。",
    "You can ask for one question about this selection. An understanding is your perspective and does not count as another event.",
    "選んだ内容について一つ質問を受けられます。理解はあなたの見方で、別の出来事には数えません。",
  ],
  local: [
    "這次只在本機回看。請移除已略過、暫放、AI 協作或出處已變動的內容，再一起看。",
    "Local review only. Exclude skipped, paused or AI-assisted items and those whose sources changed.",
    "端末内でのみ振り返れます。スキップ・保留・AI 補助・出典変更のある項目を除いてください。",
  ],
  moments: ["片刻", "Moments", "出来事"],
  ideas: ["我的理解", "My understandings", "私の理解"],
  context: [
    "一起看的理解只在本次開啟期間列為參考，重新開啟後只保留片刻出處。",
    "Selected understandings are shown as references for this session. Only moment references appear here after reopening.",
    "選んだ理解は今回の参照用です。開き直すとここには出来事の出典だけが表示されます。",
  ],
  compare: [
    "是兩件不同的事，查看分享內容",
    "These are separate events. Review sharing",
    "別々の出来事です。共有内容を確認",
  ],
  recurrence: [
    "看看有沒有重複的情境",
    "Look for recurring situations",
    "繰り返す状況を振り返る",
  ],
  change: [
    "看看不同時候的變化",
    "Compare different times",
    "時期による違いを見る",
  ],
  perspective: [
    "帶著觀點提問",
    "Ask about my perspective",
    "自分の見方について質問する",
  ],
  ask: ["只問一個問題", "Ask one question", "一つだけ質問する"],
  write: ["自己寫一份理解", "Write my own understanding", "自分で理解を書く"],
  edit: ["修改", "Edit ", "編集 "],
  needsMoment: [
    "可以選一份理解來修改。要另寫一份，請先選一個片刻。",
    "Choose an understanding to edit. To write a new one, first select a moment.",
    "理解を一つ選んで編集できます。新しく書くには先に出来事を選んでください。",
  ],
  recurring: ["重複的情境", "Recurring situations", "繰り返す状況"],
  changes: ["不同時候的變化", "Differences over time", "時期による違い"],
  separateDays: [
    "需要不同日期的片刻。",
    "Choose moments from different dates.",
    "日付の異なる出来事を選んでください。",
  ],
  outOfRange: [
    "有片刻不在這段時間內，請返回調整日期或選取。",
    "Some moments are outside this range. Go back to change the dates or selection.",
    "期間外の出来事があります。戻って日付か選択を変更してください。",
  ],
  minimum: [
    "至少要在兩個不同片刻各勾選一則相關的本人回答。",
    "Choose a relevant answer of your own for each of at least two different moments.",
    "少なくとも二つの別の出来事について、関連する自分の回答を一つずつ選んでください。",
  ],
  limits: [
    "只分享所選片刻和你勾選的回答。不同版本、分段或重述都算同一件事。",
    "Only selected moments and checked answers are included. Versions, fragments and retellings count as one event.",
    "選んだ出来事とチェックした回答だけを含めます。別の版・断片・語り直しは同じ出来事として扱います。",
  ],
  moment: ["片刻", "Moment", "出来事"],
  noAnswer: [
    "這個版本沒有可選的回答。",
    "No answers available for this version.",
    "この版に選べる回答はありません。",
  ],
  related: [
    "這些片刻是不同的事，勾選的回答和這次回看有關",
    "These are separate events and the answers I checked are relevant to this review",
    "それぞれ別の出来事で、選んだ回答は今回の振り返りに関連しています",
  ],
  proceed: ["查看分享內容", "Review sharing", "共有内容を確認"],
  sharing: [
    "這次與 AI 分享的內容",
    "What you’re sharing with AI",
    "今回 AI と共有する内容",
  ],
  draftPurpose: [
    "只協助起草。不傳送編輯中的文字。採用後仍須另按保存，才會記下理解和起草出處。",
    "Drafting only. Your unsaved edits are excluded. After using the draft, save separately to keep your understanding and its drafting sources.",
    "下書きだけを作成します。編集中の文章は含めません。採用後に別途保存すると、理解と下書きの出典が残ります。",
  ],
  oneQuestion: [
    "只提一個問題，不比較、不保存問題。",
    "One question only. No comparison. The question is not saved.",
    "質問は一つだけです。比較はせず、質問は保存しません。",
  ],
  tension: [
    "看看兩個片刻裡有哪些不同，不推論重複或改變。",
    "Compare these two moments only. No conclusions about recurrence or change.",
    "この二つの出来事だけを比較します。繰り返しや変化は推測しません。",
  ],
  ownMoment: ["本人記錄", "Your moment", "本人の記録"],
  ownView: ["本人觀點", "Your perspective", "本人の見方"],
  offline: [
    "離線合成查核 · 不外送",
    "Offline example · no transmission",
    "オフラインの例・外部送信なし",
  ],
  full: ["查看完整請求", "View full request", "リクエスト全文を見る"],
  terms: [
    "費用、資料使用與版本",
    "Costs, data use and versions",
    "費用・データの利用・バージョン",
  ],
  simulation: [
    "這次只在本機使用合成資料，不會傳給 Google，也不會產生服務費用。",
    "This example uses synthetic data on this device. Nothing is sent to Google. There is no service charge.",
    "今回は端末内で合成データのみを使用します。Google には送信されません。サービス料金はかかりません。",
  ],
  policy: [
    "只可使用已核准額度與合成內容。資料將傳給 Google，免費服務可能用於改善產品及人工審閱。請依帳戶條款核對費用與處理方式。送出後無法撤回。",
    "Use only synthetic data within the approved budget. Google receives the request. Free services may use it for product improvement and human review. Check costs and data use under your account terms. You cannot recall it once sent.",
    "承認済みの予算内で合成データのみを使用してください。リクエストは Google に送信されます。無料サービスでは製品改善や人による確認に使われる場合があります。アカウントの規約で料金と取り扱いを確認してください。送信後は取り消せません。",
  ],
  versions: ["分享內容版本", "Shared versions", "共有内容の版"],
  confirmOffline: [
    "確認合成內容，查看離線示例",
    "Confirm synthetic content and view offline example",
    "合成データを確認してオフラインの例を見る",
  ],
  confirm: [
    "同意分享並一起看看",
    "Agree and send this once",
    "同意して今回だけ送信",
  ],
  support: ["支持", "Support", "根拠"],
  counter: ["反例", "Counterexample", "反例"],
  neutral: ["無法判斷", "Uncertain", "判断できない"],
  first: ["第一個片刻", "First moment", "一つ目の出来事"],
  second: ["另一個片刻", "Other moment", "もう一つの出来事"],
  possible: ["一個可能的解釋", "One possible explanation", "一つの可能性"],
  alternative: ["也有別的可能", "Another possibility", "別の可能性"],
  unknown: ["還不確定的地方", "What remains uncertain", "まだわからないこと"],
  wording: [
    "我想留下的說法",
    "The wording I want to keep",
    "残しておきたい表現",
  ],
  none: [
    "這次還看不出明確差異，可以繼續自己寫。",
    "No clear difference emerged. You can still write in your own words.",
    "はっきりした違いは見つかりませんでした。自分で書き続けられます。",
  ],
  insufficient: [
    "這次還沒有足夠的依據，可以繼續自己寫。",
    "There is not enough evidence. You can still write in your own words.",
    "根拠が足りません。自分で書き続けられます。",
  ],
  noQuestion: [
    "這次沒有合適的問題，可以繼續自己寫。",
    "No suitable question this time. You can write on your own.",
    "今回は適切な質問がありません。自分で書けます。",
  ],
  reflect: ["一起想想", "Think it over", "一緒に考える"],
  temporary: [
    "離開後不保留這個問題。",
    "This question is discarded when you leave.",
    "離れるとこの質問は残りません。",
  ],
  refusedQuestion: [
    "已拒絕，沒有留下這個問題。",
    "Rejected. The question was discarded.",
    "拒否しました。質問は残りません。",
  ],
  difference: [
    "這兩個片刻，哪裡不一樣？",
    "How do these two moments differ?",
    "二つの出来事の違いは？",
  ],
  consequence: [
    "這個說法貼近你嗎？接受會在本機留下這次的分享內容、AI 原文與你接受的說法。之後仍可以更改或刪除。",
    "Does this fit? Accepting saves the shared content, the original AI reply and your accepted wording on this device. You can edit or delete it later.",
    "この見方はしっくりきますか？採用すると、共有内容・AI の原文・採用した表現が端末に保存されます。後で編集や削除ができます。",
  ],
  accept: [
    "接受並留下這個看法",
    "Accept and save this view",
    "この見方を採用して保存",
  ],
  rewrite: ["改成自己的說法", "Use my own wording", "自分の言葉に書き換える"],
  reject: ["不符合，不留下", "Reject and discard", "拒否して破棄"],
  later: ["先不決定", "Decide later", "今は決めない"],
  rejected: [
    "已拒絕，沒有留下這次的 AI 內容。",
    "Rejected. The AI content was discarded.",
    "拒否しました。今回の AI の内容は残りません。",
  ],
  acceptEdited: [
    "接受並留下修改後的說法",
    "Accept and save my edits",
    "編集した表現を採用して保存",
  ],
  saved: [
    "已留下。可在片刻列表的「一起回看的看法」查看。",
    "Saved. Open Review history in the moment list.",
    "保存しました。出来事の一覧の「振り返りの履歴」で確認できます。",
  ],
  history: ["一起回看的看法", "Review history", "振り返りの履歴"],
  empty: [
    "還沒有留下看法。",
    "No saved views yet.",
    "保存した見方はありません。",
  ],
  accepted: ["我接受的看法", "My accepted view", "採用した見方"],
  invalidated: [
    "依據已變動，這個看法已失效",
    "Sources changed. This view is no longer valid.",
    "出典が変わり、この見方は無効になりました。",
  ],
  original: [
    "當時的出處與 AI 原文",
    "Original sources and AI reply",
    "当時の出典と AI の原文",
  ],
  byAI: [
    "AI 提出，本人接受",
    "Suggested by AI, accepted by you",
    "AI が提案し、本人が採用",
  ],
  byMe: ["本人修改後接受", "Edited and accepted by you", "本人が編集して採用"],
  cleared: [
    "已清除當時分享的內容與 AI 原件，保留你接受的說法供閱讀。",
    "The shared content and original AI reply were cleared. Your accepted wording is still available to read.",
    "共有内容と AI の原文は消去されました。採用した表現は引き続き読めます。",
  ],
  pastCleared: [
    "舊版內容已清除。",
    "Previous text cleared.",
    "旧版の本文は消去済みです。",
  ],
  purge: ["清除這一版", "Clear this version", "この版を消去"],
  revise: ["修改這個看法", "Edit this view", "この見方を編集"],
  remove: ["刪除這個看法", "Delete this view", "この見方を削除"],
  saveVersion: ["保存新版本", "Save new version", "新版を保存"],
  purgeTitle: ["清除這一版？", "Clear this version?", "この版を消去しますか？"],
  removeTitle: [
    "刪除這個看法？",
    "Delete this view?",
    "この見方を削除しますか？",
  ],
  purgeHint: [
    "清除指定版本文字，保留版本紀錄與當時 AI 原件。",
    "Clears this version’s text. Keeps version history and the original AI reply.",
    "この版の本文を消去します。版の履歴と AI の原文は残ります。",
  ],
  removeHint: [
    "同時清除各版、AI 原文與當次分享副本。原本的片刻不受影響。",
    "Deletes all versions, the original AI reply and the shared copy. The original moments are unaffected.",
    "すべての版、AI の原文、共有した複製を消去します。元の出来事は残ります。",
  ],
  purgeYes: ["確認清除", "Confirm clearing", "消去を確定"],
  removeYes: ["確認刪除", "Confirm deletion", "削除を確定"],
  draftHelp: ["試試 AI 協助起草", "Try an AI draft", "AI で下書きする"],
  draftHeading: ["AI 起草的寫法", "AI draft", "AI の下書き"],
  dismissDraft: ["先不用這個寫法", "Dismiss this draft", "この下書きを閉じる"],
  noEdit: [
    "只是一個起點，還沒有改動你的文字。",
    "This is a starting point. Your text hasn’t changed.",
    "下書きは参考用です。入力した文章はまだ変わっていません。",
  ],
  replaceDraft: [
    "用這個寫法取代，再修改",
    "Replace my text and edit",
    "この下書きに置き換えて編集",
  ],
  useDraft: [
    "放入輸入欄，再修改",
    "Use this draft and edit",
    "入力欄に入れて編集",
  ],
  undoDraft: [
    "復原起草前的文字",
    "Restore my previous text",
    "下書き前の文章に戻す",
  ],
  lostDraft: [
    "起草已失效。請先復原起草前的文字，再自行撰寫或重新起草。",
    "The draft expired. Restore your previous text before writing or drafting again.",
    "下書きは無効になりました。元の文章に戻してから書き直してください。",
  ],
  saveDraft: ["留下這份理解", "Save this understanding", "この理解を保存"],
  updateDraft: ["更新這份理解", "Update this understanding", "この理解を更新"],
  noDraft: [
    "這次沒有合適的起草內容，可以繼續自己寫。",
    "No suitable draft this time. You can keep writing.",
    "今回は適切な下書きがありません。自分で書き続けられます。",
  ],
  core_transmission_unknown: [
    "送出結果未知，請勿重送。可到設定查看傳送紀錄。",
    "Unknown outcome. Do not resend. See the transmission history in Settings.",
    "送信結果は不明です。再送せず、設定で送信履歴を確認してください。",
  ],
  core_quota: [
    "這次的可用額度不足，沒有自動重送。",
    "Insufficient quota. No automatic retry.",
    "利用枠が不足しています。自動再送はしていません。",
  ],
  core_access_refused: [
    "服務拒絕了這次存取，沒有自動重送。",
    "The service denied access. No automatic retry.",
    "アクセスが拒否されました。自動再送はしていません。",
  ],
  core_service_unavailable: [
    "這次無法使用服務，沒有自動重送。",
    "Service unavailable. No automatic retry.",
    "サービスを利用できません。自動再送はしていません。",
  ],
  core_output_capacity: unused(
    "Gemini 生成回覆時達到輸出上限，回答沒有完成。這個提示不代表選了太多內容。",
    "Gemini reached its output limit before finishing. This does not mean you selected too much.",
    "Gemini の回答が出力上限に達し、途中で終了しました。選択内容が多すぎるという意味ではありません。",
  ),
  core_dialogue_blocked: unused(
    "Gemini 根據服務規則限制了這次回覆。",
    "Gemini restricted this response under its service rules.",
    "Gemini のポリシーにより応答が制限されました。",
  ),
  core_dialogue_envelope: unused(
    "Gemini 已回應，但無法核對為一份完整的分析。",
    "Gemini responded, but a single complete analysis could not be verified.",
    "Gemini から応答がありましたが、完全な分析を一件確認できませんでした。",
  ),
  core_dialogue_format: unused(
    "Gemini 回覆的分析欄位不完整或格式不符。",
    "Gemini returned missing or malformed analysis fields.",
    "Gemini の分析に不足項目または形式の誤りがあります。",
  ),
  core_dialogue_sources: unused(
    "Gemini 列出的出處數量、順序或類型與這次選取不符。",
    "The source list did not match the selected items, order or types.",
    "出典の件数、順番または種類が今回の選択と一致しません。",
  ),
  core_dialogue_quote: unused(
    "Gemini 的引文無法在對應的片刻或理解中逐字找到唯一出處。",
    "A quotation could not be matched exactly and uniquely to its source.",
    "引用箇所を元の記録内で一意に照合できませんでした。",
  ),
  core_dialogue_notes: unused(
    "Gemini 的引文與這次分享的補充無法逐一核對。",
    "Quotations did not match the shared clarifications.",
    "今回共有した補足と引用を照合できませんでした。",
  ),
  core_dialogue_question: unused(
    "Gemini 沒有依格式提出一個完整的問題。",
    "Gemini did not return one complete question in the expected format.",
    "Gemini から指定形式の質問を一つ取得できませんでした。",
  ),
  core_dialogue_hypotheses: unused(
    "Gemini 沒有依要求提出兩種不同的可能解釋。",
    "Gemini did not provide two distinct tentative explanations as requested.",
    "異なる二つの仮説が指定どおりに提示されませんでした。",
  ),
  core_dialogue_prose: unused(
    "Gemini 的分析含有不適合採用的推論或語句。",
    "The analysis contained an unsupported inference or unsuitable wording.",
    "分析に裏付けのない推論または不適切な表現が含まれます。",
  ),
  core_comparison_reply_invalid: unused(
    "收到的回覆無法核對為這次要求的分析。",
    "The response could not be verified for this analysis.",
    "今回の分析に対する応答を確認できませんでした。",
  ),
  core_comparison_changed: [
    "內容或這次授權已變動，請重新核對。沒有自動重送。",
    "The content or authorization changed. Review it again. No automatic retry.",
    "内容または許可が変わりました。再確認してください。自動再送はしていません。",
  ],
  core_invalid_comparison: [
    "這次無法核對選取。請確認版本、內容長度和是否重複，再決定要不要繼續。沒有自動重送。",
    "Check the versions, length and possible duplicates before continuing. No automatic retry.",
    "版・長さ・重複を確認してください。自動再送はしていません。",
  ],
} satisfies Record<string, Labels>;

const translations = [0, 1, 2].map((i) =>
  Object.freeze(
    Object.fromEntries(
      Object.entries(labels).map(([k, v]) => [k, v[i]]),
    ) as Record<keyof typeof labels, string>,
  ),
);
export function reviewText(locale = "zh-TW") {
  return translations[locale === "en" ? 1 : locale === "ja" ? 2 : 0];
}
