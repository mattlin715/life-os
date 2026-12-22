import React, { useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type Row = Record<string, string | null | number | boolean>;
interface Snapshot {
  exportedAt: string;
  manifest: { counts: Record<string, number>; bundleDigest: string };
  momentTitles: Row[];
  sourceRevisions: Row[];
  understandingRevisions: Row[];
  understandingSources: Row[];
  attempts: Row[];
  recordRevisions: Row[];
  recordInputs: Row[];
  reviewEvents: Row[];
  lifecycleEvents: Row[];
}
const request = <T,>(op: string, fields = {}) =>
  invoke<T>("v15_core", { request: { op, ...fields } });
const statusText = {
  stored: "金鑰已在本機加密保存，尚未驗證服務。",
  empty: "本機未保存金鑰。",
  cancelled: "已取消。",
  written: "已寫入所選文件。",
};
type Status = { state: keyof typeof statusText };
export function PrivateTools() {
  const [doc, set] = useState<Snapshot | null>(null);
  const [message, say] = useState("");
  const [busy, lock] = useState(false);
  const [kind, filter] = useState("all");
  const [query, find] = useState("");
  const [authority, choose] = useState("all");
  const [history, show] = useState("any");
  async function run(job: () => Promise<string>) {
    if (busy) return;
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
  function key(action: string) {
    void run(
      async () =>
        statusText[(await request<Status>("credential", { action })).state],
    );
  }
  const title = (id: Row[string]) =>
    String(doc?.momentTitles.find((t) => t.revision === id)?.title ?? "");
  const sources = (id: Row[string]) =>
    doc?.understandingSources
      .filter((s) => s.understanding_revision_id === id)
      .sort((a, b) => Number(a.ordinal) - Number(b.ordinal)) ?? [];
  const source = (id: Row[string]) =>
    doc?.sourceRevisions.find((m) => m.id === id);
  const label = (row: Row) => String(row.title ?? "") || title(row.id);
  const text = (row: Row) => String(row.body ?? row.content ?? row.text ?? "");
  const rows = doc
    ? [
        ...doc.sourceRevisions.map((row) => ({ row, type: "片刻" })),
        ...doc.understandingRevisions.map((row) => ({ row, type: "理解" })),
        ...doc.recordRevisions.map((row) => ({ row, type: "已審問答與參考" })),
      ]
        .filter(
          ({ row, type }) =>
            (kind === "all" || kind === type) &&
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
      <section className="panel">
        <h2>Gemini 金鑰</h2>
        <p>
          僅限合成測試。由 Android 保管，不會在這裡顯示。設定金鑰不會送出內容。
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
      <section className="panel">
        <h2>我的記錄與出處</h2>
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
        {doc && (
          <>
            <p>
              這是 {new Date(doc.exportedAt).toLocaleString("zh-TW")}{" "}
              的本機快照。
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
            <p>找到 {rows.length} 個版本</p>
            {rows.map(({ row: r, type }) => {
              const dependencies = doc.understandingSources.filter(
                (s) => s.source_revision_id === r.id,
              );
              const attempt = doc.attempts.find((a) => a.id === r.attempt);
              return (
                <details key={String(r.id)}>
                  <summary>
                    {type} · {label(r) || text(r).slice(0, 36) || "正文已清除"}{" "}
                    · {r.is_current ? "目前" : "歷史"}
                  </summary>
                  <small>
                    {String(r.created_at ?? r.reviewed_at)} ·{" "}
                    {String(r.author ?? r.authorship)} ·{" "}
                    {r.seq ?? r.revision_number ?? "已審"}
                  </small>
                  <p className="a-prose">{text(r) || "已清除"}</p>
                  {sources(r.id).map((s) => {
                    const then = source(s.source_revision_id);
                    const now =
                      then &&
                      doc.sourceRevisions.find(
                        (m) => m.source_id === then.source_id && m.is_current,
                      );
                    return (
                      <div key={String(s.id)}>
                        <h3>
                          {s.ordinal} · {s.role === "start" ? "起點" : "出處"}
                        </h3>
                        {!then ? (
                          "片刻已移除"
                        ) : (
                          <>
                            <p>
                              當時第 {then.revision_number} 版 · {label(then)}{" "}
                              {text(then)}
                            </p>
                            {then.is_current ? (
                              "仍為目前版本"
                            ) : now ? (
                              <p>
                                目前第 {now.revision_number} 版 · {label(now)}{" "}
                                {text(now)}
                              </p>
                            ) : (
                              "目前已移除"
                            )}
                          </>
                        )}
                      </div>
                    );
                  })}
                  {type === "片刻" && (
                    <>
                      <p>這一版被 {dependencies.length} 個理解版本引用。</p>
                      {dependencies.map((d) => {
                        const v = doc.understandingRevisions.find(
                          (u) => u.id === d.understanding_revision_id,
                        );
                        return (
                          v && (
                            <p key={String(d.id)}>
                              {label(v) || text(v).slice(0, 32)} · 第 {v.seq} 版
                            </p>
                          )
                        );
                      })}
                    </>
                  )}
                  {attempt && (
                    <p>
                      {attempt.provider} · {attempt.model} · {attempt.purpose} ·{" "}
                      {attempt.outcome}
                    </p>
                  )}
                  {doc.recordInputs
                    .filter((i) => i.revision === r.id)
                    .map((i) => (
                      <p key={String(i.id)}>
                        {i.role} · {i.state} ·{" "}
                        {i.source_revision ?? i.parent_revision}
                      </p>
                    ))}
                  <small>版本識別碼 {r.id}</small>
                </details>
              );
            })}
            <details>
              <summary>審閱與傳送紀錄</summary>
              {doc.attempts.length +
                doc.reviewEvents.length +
                doc.lifecycleEvents.length ===
                0 && <p>尚無紀錄。</p>}
              {doc.attempts.map((a) => (
                <p key={String(a.id)}>
                  {a.provider} · {a.model} · {a.purpose} · {a.outcome} ·{" "}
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
            <h3>匯出全部記錄</h3>
            <p>
              包含未篩選的歷史、作者、出處及傳送紀錄。不含小提醒、金鑰或未存草稿。外部副本無法撤回，請選擇私密的本機位置。此
              JSON 無法用來還原。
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
      <p role="status">{busy ? "正在核對…" : message}</p>
    </>
  );
}
