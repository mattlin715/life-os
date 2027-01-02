import React, { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

import { DecisionHistory, Lineage, nameOf, prose } from "./Lineage";
export type Row = Record<string, string | null | number | boolean>;
export interface Snapshot {
  application: { schemaVersion: number; version: string };
  assistance: Row[];
  viewLinks: Row[];
  records: Row[];
  exportedAt: string;
  manifest: { counts: Record<string, number>; bundleDigest: string };
  momentTitles: Row[];
  sourceRevisions: Row[];
  understandingRevisions: Row[];
  understandingSources: Row[];
  attempts: Row[];
  comparisonAttempts: Row[];
  comparisonInputs: Row[];
  comparisonAdoptions: Row[];
  recordRevisions: Row[];
  recordInputs: Row[];
  coreDecisions: Row[];
  reviewEvents: Row[];
  lifecycleEvents: Row[];
}
const terminalOutcomes = new Set([
  "failed",
  "cancelled",
  "stale",
  "invalid",
  "insufficient",
  "none",
  "rejected",
  "expired",
  "removed",
]);
const request = <T,>(op: string, fields = {}) =>
  invoke<T>("v15_core", { request: { op, ...fields } });
const statusText = {
  enabled: "本機查核已開啟。每次傳送前仍需核對並同意。",
  disabled: "已停用。已送出的內容無法撤回。",
  denied: "未開啟。無法核對原安裝、期限或額度。請勿重裝、清除資料或變更裝置時間。",
  stored: "金鑰已在本機加密保存，尚未驗證服務。",
  empty: "本機未保存金鑰。",
  cancelled: "已取消。",
  written: "已寫入所選文件。",
};
type Status = { state: keyof typeof statusText };
export function PrivateTools({
  mode = "all",
  isLab = false,
}: {
  mode?: "all" | "credentials" | "versions";
  isLab?: boolean;
}) {
  const [lang, language] = useState<"zh-TW" | "en" | "ja">("zh-TW");
  const [category, selectCategory] = useState("all");
  const [doc, set] = useState<Snapshot | null>(null);
  const [message, say] = useState("");
  const [busy, lock] = useState(false);
  const [kind, filter] = useState("all");
  const [query, find] = useState("");
  const [authority, choose] = useState("all");
  const [history, show] = useState("any");
  const [clearing, selectAudit] = useState<Row | null>(null);
  useEffect(() => {
    const cancel = () => selectAudit(null);
    document.addEventListener("visibilitychange", cancel);
    return () => document.removeEventListener("visibilitychange", cancel);
  }, []);
  function clearAudit(row: Row) {
    if (clearing !== row || !doc?.comparisonAttempts.includes(row)) return;
    void run(async () => {
      await request("comparison", {
        request: {
          action: "clear_audit",
          id: row.id,
          outcome: row.outcome,
          expiry: row.expiry,
          confirmed: true,
        },
      });
      set(await request<Snapshot>("inspect"));
      return nameOf("auditCleared", lang);
    });
  }
  async function run(job: () => Promise<string>) {
    if (busy) return;
    selectAudit(null);
    lock(true);
    say("");
    try {
      say(await job());
    } catch (err) {
      set(null);
      say(
        String(err).match(/core_export_(changed|expired)/)
          ? "資料已變動或核對已過期，請重新查看。"
          : "無法確認結果。請檢查本機狀態或所選文件是否完整。",
      );
    } finally {
      lock(false);
    }
  }
  useEffect(() => {
    if (mode === "versions")
      void run(async () => {
        set(await request<Snapshot>("inspect"));
        return "";
      });
  }, [mode]);
  function key(action: string) {
    void run(
      async () =>
        statusText[(await request<Status>("credential", { action })).state],
    );
  }
  const title = (id: Row[string]) =>
    String(doc?.momentTitles.find((t) => t.revision === id)?.title ?? "");
  const label = (row: Row) => String(row.title ?? "") || title(row.id);
  const text = prose;
  const rows = doc
    ? [
        ...doc.sourceRevisions.map((row) => ({ row, type: "片刻" })),
        ...doc.understandingRevisions.map((row) => ({ row, type: "理解" })),
        ...doc.recordRevisions.map((row) => ({ row, type: "已審問答與參考" })),
      ]
        .filter(
          ({ row, type }) =>
            (kind === "all" || kind === type) &&
            (category === "all" ||
              doc.records.some(
                (r) => r.id === row.record && r.kind === category,
              )) &&
            (authority === "all" ||
              authority === (row.author ?? row.authorship)) &&
            (history === "any" ||
              history ===
                (row.contentState === "purged"
                  ? "purged"
                  : row.is_current
                    ? "current"
                    : "old")) &&
            (label(row) + " " + text(row))
              .normalize("NFKC")
              .toLowerCase()
              .includes(query.trim().normalize("NFKC").toLowerCase()),
        )
        .sort((a, b) =>
          String(b.row.created_at ?? b.row.reviewed_at).localeCompare(
            String(a.row.created_at ?? a.row.reviewed_at),
          ),
        )
    : [];
  return (
    <>
      {mode !== "versions" && (
        <section className="panel">
          <h2>{isLab ? "獨立合成測試（Life OS Lab）" : "本人限定查核"}</h2>
          <p>
            {isLab
              ? "獨立合成測試版本（與舊版 Life OS Core 完全隔離）。無 7 天或 48 次強制截止鎖，請自行對照 Google AI Studio 免費額度。每次傳送仍須本人明示同意，程序重開後須重新開啟。"
              : "僅限原查核裝置的合成資料。更新前後合計最多 48 次，失敗也計入。跨片刻外送尚未開放。程序重開後須重新確認資格。"}
          </p>
          <button disabled={busy} onClick={() => key("trial")}>
            {isLab ? "查看測試狀態與累計送出次數" : "查看剩餘額度與查核狀態"}
          </button>
          <h2>Gemini 金鑰</h2>
          <p>
            僅限合成測試。由 Android
            保管，不會在這裡顯示。設定金鑰不會送出內容。
          </p>
          <button disabled={busy} onClick={() => key("status")}>
            查看金鑰狀態
          </button>
          <button disabled={busy} onClick={() => key("enter")}>
            輸入或更新金鑰
          </button>
          <button disabled={busy} onClick={() => key("clear")}>
            清除金鑰
          </button>
        </section>
      )}
      {mode !== "credentials" && (
        <section className="panel">
          <h2>我的記錄與出處</h2>
          {(mode !== "versions" || (!busy && !doc)) && (
            <>
              <button
                disabled={busy}
                onClick={() => {
                  if (doc) {
                    set(null);
                    say("");
                  } else
                    void run(async () => {
                      set(await request<Snapshot>("inspect"));
                      return "";
                    });
                }}
              >
                {doc ? "關閉核對" : "查看版本與匯出"}
              </button>
            </>
          )}
          {doc && (
            <>
              <p>
                這是 {new Date(doc.exportedAt).toLocaleString("zh-TW")}{" "}
                的本機快照。展開下方記錄就能讀原文、版本和出處。
              </p>
              <label>
                哪類記錄
                <select value={kind} onChange={(e) => filter(e.target.value)}>
                  <option value="all">全部記錄</option>
                  {["片刻", "理解", "已審問答與參考"].map((k) => (
                    <option key={k}>{k}</option>
                  ))}
                </select>
              </label>
              <label>
                作者
                <select
                  value={authority}
                  onChange={(e) => choose(e.target.value)}
                >
                  <option value="all">全部作者</option>
                  <option value="user">本人</option>
                  <option value="ai">AI</option>
                  <option value="adopted_ai">採用 AI 原文</option>
                  <option value="assisted">採用後修改</option>
                </select>
              </label>
              <label>
                版本狀態
                <select value={history} onChange={(e) => show(e.target.value)}>
                  <option value="any">全部版本</option>
                  <option value="current">目前</option>
                  <option value="old">過去版本</option>
                  <option value="purged">正文已清除</option>
                </select>
              </label>
              <label>
                名稱或正文
                <input value={query} onChange={(e) => find(e.target.value)} />
              </label>
              <label>
                問答或參考類別
                <select
                  value={category}
                  onChange={(e) => selectCategory(e.target.value)}
                >
                  <option value="all">全部類別</option>
                  {[
                    "question",
                    "answer",
                    "observation",
                    "response",
                    "supplement",
                  ].map((k) => (
                    <option value={k} key={k}>
                      {nameOf(k, lang)}
                    </option>
                  ))}
                </select>
              </label>
              <label>
                出處說明語言
                <select
                  value={lang}
                  onChange={(e) => {
                    selectAudit(null);
                    language(e.target.value as typeof lang);
                  }}
                >
                  <option value="zh-TW">繁體中文</option>
                  <option value="en">English</option>
                  <option value="ja">日本語</option>
                </select>
              </label>
              <small>
                只切換版本出處與決定的說明，保留記錄原文與繁體中文介面。
              </small>
              <p>找到 {rows.length} 個版本</p>
              {rows.map(({ row: r, type }) => {
                return (
                  <details key={String(r.id)}>
                    <summary>
                      {type} ·{" "}
                      {label(r) || text(r).slice(0, 36) || "正文已清除"} ·{" "}
                      {r.is_current ? "目前" : "歷史"}
                    </summary>
                    <p className="a-prose">
                      {text(r) || nameOf("purged", lang)}
                    </p>
                    <Lineage doc={doc} row={r} lang={lang} />
                  </details>
                );
              })}
              <details>
                <summary onClick={() => selectAudit(null)}>
                  審閱與傳送紀錄
                </summary>
                {doc.comparisonAttempts.length +
                  doc.attempts.length +
                  doc.reviewEvents.length +
                  doc.lifecycleEvents.length ===
                  0 && <p>尚無紀錄。</p>}
                {doc.comparisonAttempts.map((a) => {
                  const canClear =
                    typeof a.expiry === "number" &&
                    a.retries === 0 &&
                    terminalOutcomes.has(String(a.outcome));
                  const outcome =
                    (
                      {
                        uncertain: "unknown",
                        rejected: "userRejected",
                        invalid: "rejected",
                        none: "noHypothesis",
                      } as Record<string, string>
                    )[String(a.outcome)] ?? a.outcome;
                  return (
                    <p key={String(a.id)}>
                      {a.provider} · {a.model} · {nameOf(a.purpose, lang)} ·{" "}
                      {nameOf(outcome, lang)} ·{" "}
                      {new Date(Number(a.consumed) * 1000).toLocaleString(lang)}
                      {a.expiry && (
                        <>
                          <br />
                          {nameOf("retainedUntil", lang)} ·{" "}
                          {new Date(Number(a.expiry) * 1000).toLocaleString(
                            lang,
                          )}
                        </>
                      )}
                      {a.cleanup_error && (
                        <>
                          <br />
                          {nameOf("retryCleanup", lang)} · {a.cleanup_error} ·{" "}
                          {a.retries}
                        </>
                      )}
                      {canClear && (
                        <>
                          <br />
                          <button
                            disabled={busy || clearing === a}
                            onClick={() => selectAudit(a)}
                          >
                            {nameOf("clearAudit", lang)}
                          </button>
                          {clearing === a && (
                            <>
                              <br />
                              {nameOf("clearScope", lang)}
                              <br />
                              <button
                                disabled={busy}
                                onClick={() => selectAudit(null)}
                              >
                                {nameOf("cancelClear", lang)}
                              </button>
                              <button
                                disabled={busy}
                                onClick={() => clearAudit(a)}
                              >
                                {nameOf("confirmClear", lang)}
                              </button>
                            </>
                          )}
                        </>
                      )}
                    </p>
                  );
                })}
                {doc.attempts.map((a) => (
                  <p key={String(a.id)}>
                    {a.provider} · {a.model} · {nameOf(a.purpose, lang)} ·{" "}
                    {nameOf(a.outcome, lang)} ·{" "}
                    {new Date(Number(a.consumed_at) * 1000).toLocaleString(
                      "zh-TW",
                    )}
                  </p>
                ))}
                {[...doc.reviewEvents, ...doc.lifecycleEvents].map((e) => (
                  <p key={String(e.id)}>
                    {e.occurred_at} · {e.actor} · {e.decision ?? e.event_type} ·{" "}
                    {e.subject_revision_id}
                  </p>
                ))}
              </details>
              <DecisionHistory doc={doc} lang={lang} />
              <h3>匯出全部記錄</h3>
              <p>
                這份 JSON 供程式核對記錄與出處。換手機時無法用它匯入或還原。
              </p>
              <p>
                檔案包含 {doc.sourceRevisions.length} 個片刻版本、
                {doc.understandingRevisions.length} 個理解版本及{" "}
                {doc.recordRevisions.length}{" "}
                個問答與參考版本，包含已清除的版本標記。
              </p>
              <p>
                匯出不受上方篩選影響，包含歷史、作者、出處、本人決定、傳送紀錄、私人標籤、一起回看的看法、已接受的
                AI
                原文和分享副本。不含小提醒、金鑰、未存草稿或已清除的原文。外部副本無法撤回，請選擇私密的本機位置。
              </p>
              <button
                disabled={busy}
                onClick={() =>
                  void run(
                    async () =>
                      statusText[
                        (
                          await request<Status>("export", {
                            at: doc.exportedAt,
                            digest: doc.manifest.bundleDigest,
                            confirmed: true,
                          })
                        ).state
                      ],
                  )
                }
              >
                確認匯出全部記錄，選擇位置
              </button>
            </>
          )}
        </section>
      )}
      <p role="status">{busy ? "正在核對…" : message}</p>
    </>
  );
}
