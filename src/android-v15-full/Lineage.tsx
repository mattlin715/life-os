import React from "react";
import type { Snapshot, Row } from "./PrivateTools";

type Language = "zh-TW" | "en" | "ja";
const words = {
  history: [
    "本人決定與清除紀錄",
    "Decisions and removals",
    "本人の選択と消去履歴",
  ],
  decisionNote: [
    "留下供閱讀不表示認同推論。拒絕與跳過只留決定和摘要，不會用來生成或查找。",
    "Saving for reading does not imply agreement. Rejected and skipped content is cleared. Decisions and digests are excluded from retrieval and generation.",
    "閲覧用の保存は推論への同意を意味しません。拒否・スキップした本文は消去され、決定と要約値は検索にも生成にも使いません。",
  ],
  confirmed: ["審閱後保存", "Reviewed and saved", "確認して保存"],
  userRejected: ["本人拒絕", "Rejected by you", "本人が拒否"],
  skipped: ["本人跳過", "Skipped by you", "本人がスキップ"],
  corrected: ["本人更正", "Corrected by you", "本人が訂正"],
  superseded: ["已有新版", "Superseded", "旧版"],
  invalidated: [
    "依據變動，已失效",
    "Invalidated after an input changed",
    "出典の変更により無効",
  ],
  deleted: ["本人刪除", "Deleted by you", "本人が削除"],
  system: ["系統", "System", "システム"],
  user: ["本人", "You", "本人"],
  ai: ["AI 參考", "AI reference", "AI の参考情報"],
  assisted: [
    "本人修改 AI 草稿",
    "AI draft edited by you",
    "AI の下書きを本人が編集",
  ],
  adopted_ai: ["採用 AI 原文", "AI draft adopted as written", "AI 原文を採用"],
  question: ["AI 問題", "AI question", "AI の質問"],
  answer: ["本人回答", "Your answer", "本人の回答"],
  observation: ["AI 觀察", "AI observation", "AI の観察"],
  response: ["AI 回應", "AI response", "AI の応答"],
  supplement: ["本人補充", "Your clarification", "本人の補足"],
  interpretation: ["暫時解釋", "Tentative explanation", "暫定的な解釈"],
  moment: ["片刻", "Moment", "ひとこま"],
  view: ["理解", "Understanding", "理解"],
  alternate: ["另一個角度", "Another perspective", "別の視点"],
  draft: ["起草", "Draft", "下書き"],
  feedback: ["問答回饋", "Feedback on the answer", "回答へのフィードバック"],
  counterexample: ["重新考慮補充", "Reconsideration", "補足を踏まえた再検討"],
  view_draft: ["協助起草理解", "Drafting an understanding", "理解の下書き"],
  adopted: ["已採用", "Adopted", "採用済み"],
  recurrence_review: ["重複的情境", "Recurring situations", "繰り返す場面"],
  change_review: ["不同時候的變化", "Changes over time", "時間による変化"],
  tension_review: [
    "兩個片刻的差異",
    "Two-moment comparison",
    "二つの出来事の違い",
  ],
  perspective_question: [
    "帶著觀點提問",
    "Perspective question",
    "見方を振り返る問い",
  ],
  accepted: ["本人接受", "Accepted by you", "本人が採用"],
  candidate: [
    "尚未接受，只在這次回看中顯示",
    "Not accepted, shown in this session only",
    "未採用。このセッションのみ表示",
  ],
  expired: [
    "已過期，沒有保留回覆",
    "Expired, reply not retained",
    "期限切れ。応答は未保存",
  ],
  insufficient: ["內容不足", "Insufficient context", "情報不足"],
  noHypothesis: ["沒有提出看法", "No hypothesis", "仮説なし"],
  stale: [
    "內容已變動，停止處理",
    "Inputs changed, processing stopped",
    "内容変更により処理を停止",
  ],
  retryCleanup: [
    "未完成清理，下次再核對",
    "Cleanup pending, will recheck next time",
    "消去未完了。次回再確認",
  ],
  clearAudit: [
    "提前清除此筆紀錄",
    "Clear this log entry early",
    "この履歴を期限前に消去",
  ],
  clearScope: [
    "只清除這筆傳送紀錄，無法復原。片刻、理解與操作收據會保留。已送出的內容無法撤回，已匯出的副本不受影響。",
    "This permanently clears only this log entry. Moments, understandings and operation receipts remain. It cannot recall sent content or change exported copies.",
    "この送信履歴だけを消去します。元に戻せません。ひとこま、理解、操作の記録は残ります。送信の取り消しや、書き出したコピーの変更はできません。",
  ],
  cancelClear: ["取消清除", "Cancel clearing", "消去をキャンセル"],
  confirmClear: [
    "確認清除此筆紀錄",
    "Confirm clearing this entry",
    "この履歴の消去を確定",
  ],
  auditCleared: [
    "已清除這筆傳送紀錄。",
    "Log entry cleared.",
    "送信履歴を1件消去しました。",
  ],
  retainedUntil: ["預定清理", "Scheduled cleanup", "消去予定"],
  sent: ["已送出並取得回覆", "Sent and answered", "送信・応答済み"],
  failed: ["未取得可用回覆", "No usable reply", "利用できる応答なし"],
  rejected: ["回覆未通過檢查", "Reply failed validation", "応答の検証に失敗"],
  cancelled: ["已取消", "Cancelled", "キャンセル済み"],
  unknown: [
    "結果未知，請勿重送",
    "Unknown outcome, do not resend",
    "結果不明。再送しないでください",
  ],
  current: ["目前", "Current", "現在"],
  old: ["過去版本", "Superseded", "過去の版"],
  purged: ["正文已清除", "Text cleared", "本文消去済み"],
  session_only: [
    "當次使用，沒有保存原文",
    "Used for this session only",
    "このセッションのみ。原文は未保存",
  ],
  removed: ["已移除", "Removed", "削除済み"],
  prior: ["版本與作者", "Versions and authors", "版と作成者"],
  input: ["當時出處", "Exact inputs", "使用した出典"],
  output: [
    "使用這一版的記錄",
    "Records using this version",
    "この版を参照する記録",
  ],
  none: ["沒有記錄", "None recorded", "記録なし"],
  technical: [
    "識別碼與摘要",
    "Identifiers and digests",
    "識別子とダイジェスト",
  ],
  excluded: [
    "未開放跨經驗使用。每次分享都須重新同意。",
    "Cross-experience use is closed. Each disclosure needs fresh consent.",
    "経験をまたぐ利用は無効です。共有するたびに同意が必要です。",
  ],
  origin: [
    "出處只說明內容怎麼來的，不能證明推測為真。",
    "Provenance describes origin. It cannot prove a hypothesis.",
    "出典は由来を示すだけで、推測の正しさは証明しません。",
  ],
  consent: [
    "本人曾逐次同意。只留請求摘要，無完整封包副本。",
    "One-time consent was consumed. Only a digest of the request remains.",
    "一回限りの同意を使用済みです。リクエストはダイジェストのみ保存しています。",
  ],
  local: [
    "這一版沒有直接連結的模型請求。",
    "No model request is directly linked to this version.",
    "この版に直接ひもづくモデル要求はありません。",
  ],
  changed: [
    "更正後保留舊版與本人回答，清除失效的 AI 原文。刪除整個片刻也會移除問答，理解中的引用會標示已移除。",
    "Correction preserves earlier versions and your answers but clears invalidated AI text. Deleting the moment also removes Q&A and marks references as removed.",
    "訂正すると旧版と本人の回答を残し、無効になった AI 原文を消去します。ひとこまを削除すると質問と回答も消え、参照は削除済みと表示されます。",
  ],
  removeView: [
    "修訂會增加版本。刪除這份理解會清除歷次內容、相關提醒和後來的連結，原片刻仍保留。",
    "Revision adds a version. Deletion clears this understanding, all its versions, reminder and follow-up links. Moments remain.",
    "修正は新版を作成します。理解を削除すると全版、メモ、後続リンクが消えます。元のひとこまは残ります。",
  ],
};
export function nameOf(value: unknown, lang: Language) {
  const key = String(value);
  return Object.prototype.hasOwnProperty.call(words, key)
    ? words[key as keyof typeof words][
        lang === "en" ? 1 : lang === "ja" ? 2 : 0
      ]
    : key;
}
export function prose(row: Row) {
  const plain = String(row.content ?? row.body ?? row.text ?? "");
  if (row.attempt && plain.startsWith("{")) {
    try {
      const v = JSON.parse(plain);
      if (typeof v.text === "string")
        return [v.text, v.interpretation, v.uncertainty]
          .filter(Boolean)
          .join("\n");
    } catch {
      /* Preserved verbatim below. */
    }
  }
  return plain;
}
export function DecisionHistory({
  doc,
  lang,
}: {
  doc: Snapshot;
  lang: Language;
}) {
  const t = (v: unknown) => nameOf(v, lang);
  return (
    <details lang={lang}>
      <summary>
        {t("history")} · {doc.coreDecisions.length}
      </summary>
      <p>{t("decisionNote")}</p>
      {[...doc.coreDecisions]
        .sort((a, b) => Number(b.seq) - Number(a.seq))
        .map((e) => {
          const source = doc.sourceRevisions.find(
            (r) => r.id === e.source_revision,
          );
          return (
            <article key={String(e.id)}>
              <h3>
                {t(e.subject)} ·{" "}
                {t(e.action === "rejected" ? "userRejected" : e.action)}
              </h3>
              <p>
                {t(e.actor)} ·{" "}
                {new Date(Number(e.occurred_at) * 1000).toLocaleString(lang)}
              </p>
              {source && (
                <p>
                  {t("moment")} · {source.revision_number} ·{" "}
                  {prose(source).slice(0, 64)}
                </p>
              )}
              <details>
                <summary>{t("technical")}</summary>
                <p className="a-prose">
                  {e.source_revision} · {e.revision_id} · {e.digest}
                </p>
              </details>
            </article>
          );
        })}
    </details>
  );
}
export function Lineage({
  doc,
  row,
  lang,
}: {
  doc: Snapshot;
  row: Row;
  lang: Language;
}) {
  const t = (key: unknown) => nameOf(key, lang);
  const type = (r: Row) =>
    r.source_id
      ? "moment"
      : r.understanding_id
        ? "view"
        : doc.records.find((k) => k.id === r.record)?.kind;
  const all = [
    ...doc.sourceRevisions,
    ...doc.understandingRevisions,
    ...doc.recordRevisions,
  ];
  const rev = (id: Row[string]) => all.find((v) => v.id === id);
  const same = all.filter(
    (v) =>
      type(v) === type(row) &&
      (v.record ?? v.source_id ?? v.understanding_id) ===
        (row.record ?? row.source_id ?? row.understanding_id),
  );
  const author = (r: Row) => t(r.author ?? r.authorship);
  const lifecycle = (r: Row) =>
    t(
      r.contentState === "purged" ? "purged" : r.is_current ? "current" : "old",
    );
  const describe = (r?: Row) =>
    r
      ? [
          t(type(r)),
          author(r),
          lifecycle(r),
          r.seq ?? r.revision_number,
          r.created_at ?? r.reviewed_at,
          prose(r),
        ]
          .filter(Boolean)
          .join(" · ")
      : t("removed");
  const edges = [
    ...doc.comparisonAdoptions.flatMap((d) =>
      doc.comparisonInputs
        .filter((i) => i.attempt === d.attempt && i.kind === "view")
        .map((i) => ({
          from: d.revision,
          parent: i.revision,
          role: "view",
          state: "bound",
        })),
    ),
    ...doc.understandingSources.map((e) => ({
      from: e.understanding_revision_id,
      parent: e.source_revision_id,
      role: "moment",
      state: e.state,
    })),
    ...doc.recordInputs.map((e) => ({
      from: e.revision,
      parent: e.source_revision ?? e.parent_revision,
      role: e.role,
      state: e.state,
    })),
    ...doc.viewLinks.map((e) => ({
      from: e.revision,
      parent: e.record_revision ?? e.peer_revision,
      role: e.kind === "view" ? "view" : "ai",
      state: e.state,
    })),
  ];
  const inputs = edges.filter((e) => e.from === row.id);
  const uses = edges.filter((e) => e.parent === row.id);
  const adoption = doc.comparisonAdoptions.find((d) => d.revision === row.id);
  const a =
    doc.comparisonAttempts.find((a) => a.id === adoption?.attempt) ??
    doc.attempts.find(
      (a) =>
        a.id ===
        (row.attempt ??
          doc.assistance.find((d) => d.revision === row.id)?.attempt),
    );
  return (
    <section lang={lang}>
      <h3>
        {t(type(row))} · {author(row)} · {lifecycle(row)}
      </h3>
      <p>{t("origin")}</p>
      <details>
        <summary>
          {t("prior")} · {same.length}
        </summary>
        {same.map((v) => (
          <p key={String(v.id)}>{describe(v)}</p>
        ))}
      </details>
      <h3>{t("input")}</h3>
      {inputs.length
        ? inputs.map((e, i) => (
            <p key={i}>
              {t(e.role)} ·{" "}
              {e.state === "bound" ? describe(rev(e.parent)) : t(e.state)}
            </p>
          ))
        : t("none")}
      <h3>{t("output")}</h3>
      {uses.length
        ? uses.map((e, i) => <p key={i}>{describe(rev(e.from))}</p>)
        : t("none")}
      <p>{t("excluded")}</p>
      {type(row) === "moment" && row.contentState === "present" && (
        <p>{t("changed")}</p>
      )}
      {type(row) === "view" && <p>{t("removeView")}</p>}
      {a ? (
        <>
          <p>
            {a.provider} · {a.model} · {t(a.purpose)} · {t(a.outcome)} ·{" "}
            {new Date(
              Number(a.consumed_at ?? a.consumed) * 1000,
            ).toLocaleString(lang)}
          </p>
          <p>{t("consent")}</p>
        </>
      ) : (
        <p>{t("local")}</p>
      )}
      <details>
        <summary>{t("technical")}</summary>
        <p>{row.id}</p>
        <p>{row.recordDigest}</p>
        <p>
          Schema {doc.application.schemaVersion} · Core{" "}
          {doc.application.version}
        </p>
        {a && (
          <p>
            {a.prompt_version ?? a.prompt} · v{a.packet_version} ·{" "}
            {a.packet_digest ?? a.digest}
          </p>
        )}
      </details>
    </section>
  );
}
