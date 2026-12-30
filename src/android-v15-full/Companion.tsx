import { SharingDetails } from "./SharingDetails";
import React, { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { client, type Moment } from "../android-v15-a/client";

const purposes = {
  question: "陪我想一想",
  draft: "從這個片刻起草理解",
  feedback: "根據這份問答，再陪我想想",
  alternate: "看看另一個角度",
  counterexample: "請 AI 重新考慮我的補充",
};
const fields: Record<string, string> = {
  moment: "片刻",
  answer: "回答",
  question: "問題",
  observation: "原觀察",
  interpretation: "暫時解釋",
  supplement: "補充",
};
const decisions: Record<string, string> = {
  withdraw: "撤回原解釋",
  narrow: "縮限原解釋",
  revise: "重新考慮",
  unknown: "仍然未知",
};
type Purpose = keyof typeof purposes;
type Pair = {
  id: string;
  revision: string;
  question: string | null;
  impact: {
    proof: string;
    versions: number;
    older: { id: string; text: string; at: string }[];
    comparisons: number;
    references: number;
    links: number;
  };
  answer: string;
  current: boolean;
  at: string;
};
type Preview = {
  token: string;
  purpose: Purpose;
  revision: string;
  provider: string;
  model: string;
  body: string;
  endpoint: string;
  prompt: string;
  sections: { field: string; author: string; text: string }[];
};
type Result = {
  text: string;
  uncertainty: string;
  interpretation?: string;
  decision?: string;
  citations: { field: string; quote: string }[];
};
const call = <T,>(op: string, args: object) =>
  invoke<T>("v15_core", { request: { op, ...args } });
function cancel(token: string) {
  void call("ai_cancel", { token }).catch(() => {});
}
function error(reason: unknown) {
  const errors: Record<string, string> = {
    core_no_credential:
      "請先到設定輸入合成測試專用的 Gemini 金鑰。這次沒有送出。",
    core_packet_too_large: "這次的內容超過上限，沒有截短或送出。",
    core_inactive: "畫面已離開，請重新核對。",
    core_access_refused: "服務拒絕存取。請核對金鑰與模型權限。",
    core_quota: "服務額度不足，已停止。請勿重送。",
    core_invalid_reflection: "無法確認這次內容與出處，已停止使用。",
    core_source_changed: "片刻已有新版，請重新查看。",
  };
  return (
    errors[String(reason)] ?? "這次結果待核對，請先查看保存結果。沒有自動重送。"
  );
}
export function Companion({
  moment,
  historyOnly = false,
  enabled,
  refresh,
  retained,
  expandReferences,
  ownDraft,
}: {
  moment: Moment;
  historyOnly?: boolean;
  enabled: boolean;
  refresh: () => Promise<void>;
  retained: () => Promise<void>;
  expandReferences: boolean;
  ownDraft: (title: string, body: string) => void;
}) {
  const target = { id: moment.id, revision: moment.revision };
  const [editing, selectEdit] = useState<{
    row: Pair;
    purge?: { id: string; text: string; at: string };
    body: string | null;
    review: boolean;
  } | null>(null);
  const [pairs, list] = useState<Pair[]>([]);
  const [pending, set] = useState<Preview | null>(null);
  const [result, receive] = useState<Result | null>(null);
  const [answer, write] = useState("");
  const [supplement, add] = useState<string | null>(null);
  const [busy, lock] = useState(false);
  const [message, say] = useState("");
  const [uncertain, protect] = useState(false);
  const version = useRef(0),
    token = useRef(""),
    working = useRef(false);
  const [compose, edit] = useState(false);
  const [options, reveal] = useState(expandReferences);
  const [selected, choose] = useState(false);
  const [title, name] = useState("");
  const [body, update] = useState("");
  const [saved, show] = useState(historyOnly);
  function clear() {
    version.current++;
    if (token.current) cancel(token.current);
    token.current = "";
    write("");
    set(null);
    edit(false);
    choose(false);
    name("");
    update("");
    receive(null);
    add(null);
    say("");
  }
  useEffect(() => {
    let mounted = true;
    void call<Pair[]>("answers", { target })
      .then((v) => {
        if (mounted) list(v);
      })
      .catch(() => {
        if (mounted) say("無法查回問答。");
      });
    function leave() {
      if (document.hidden && !historyOnly) {
        clear();
        say("已離開這次 AI 對話，送出的內容無法撤回。");
      }
    }
    document.addEventListener("visibilitychange", leave);
    return () => {
      mounted = false;
      version.current++;
      document.removeEventListener("visibilitychange", leave);
      if (token.current) cancel(token.current);
    };
  }, [moment.id, moment.revision]);
  useEffect(() => {
    if (!pending) return;
    const timer = setTimeout(
      () => {
        clear();
        say("這次內容已過期。");
      },
      result ? 86400000 : 120000,
    );
    return () => clearTimeout(timer);
  }, [pending, result]);
  async function job(run: (n: number) => Promise<void>, changes = false) {
    if (working.current || !enabled || uncertain) return;
    working.current = true;
    lock(true);
    say("");
    const n = ++version.current;
    try {
      await run(n);
    } catch (e) {
      if (n === version.current) {
        if (changes) {
          protect(true);
        } else clear();
        say(error(e));
      }
    } finally {
      if (changes)
        await refresh().catch(() => {
          protect(true);
          say("請查看保存結果。");
        });
      working.current = false;
      lock(false);
    }
  }
  function preview(purpose: Purpose, extra: object = {}) {
    void job(async (n) => {
      const p = await call<Preview>("ai_preview", {
        target,
        intent: { purpose, ...extra },
      });
      if (n !== version.current || document.hidden) {
        cancel(p.token);
        return;
      }
      token.current = p.token;
      set(p);
      reveal(expandReferences);
      edit(false);
      choose(false);
      name("");
      update("");
      receive(null);
      show(false);
    });
  }
  function send(p: Preview) {
    void job(async (n) => {
      const reply = await call<Result>("ai_send", {
        token: p.token,
        confirmed: true,
      });
      if (n === version.current && !document.hidden) receive(reply);
    }, true);
  }
  function decide(p: Preview, skip: boolean) {
    void job(async (n) => {
      // Remove the rejected candidate from the UI before waiting for Tx E.
      receive(null);
      set(null);
      token.current = "";
      try {
        await call("ai_decision", { token: p.token, skip, confirmed: true });
      } catch (e) {
        cancel(p.token);
        throw e;
      }
      if (n === version.current) {
        clear();
        say(
          skip
            ? "已記下跳過，沒有保留問題原文。"
            : "已記下拒絕，沒有保留這版 AI 原文。",
        );
      }
    }, true);
  }
  function changeAnswer(row: Pair, body: string | null, purge?: string) {
    void job(async (n) => {
      const edit = {
        kind: "local" as const,
        change: {
          kind: "review_answer" as const,
          id: row.id,
          proof: row.impact.proof,
          edit: purge
            ? { action: "purge" as const, revision: purge }
            : body === null
              ? { action: "delete" as const }
              : { action: "correct" as const, body },
        },
      };
      const { handle } = await client.begin(edit);
      const r = await client.submit(handle, edit);
      if (r.state !== "committed_current") throw new Error("unconfirmed");
      const rows = await call<Pair[]>("answers", { target });
      if (n === version.current) {
        list(rows);
        selectEdit(null);
        say(
          purge
            ? "已清除選取的舊版，現有回答仍保留。"
            : body === null
              ? "已移除問答，片刻仍保留。"
              : "已保留更正前的版本。",
        );
      }
    }, true);
  }
  function save(p: Preview) {
    void job(async (n) => {
      await call("ai_save", { token: p.token, answer, confirmed: true });
      const rows = await call<Pair[]>("answers", { target });
      if (n !== version.current) return;
      list(rows);
      clear();
      write("");
      show(true);
      say("已留下問答。");
    }, true);
  }
  function adopt(p: Preview, selected: boolean) {
    void job(async (n) => {
      await call("ai_adopt", { token: p.token, selected });
      if (n !== version.current) return;
      update(selected ? result!.text : "");
      choose(selected);
      edit(selected);
    });
  }
  function retain(p: Preview) {
    if (!selected && p.purpose !== "draft") {
      clear();
      ownDraft(title, body);
      return;
    }
    void job(async (n) => {
      await call("ai_retain", {
        token: p.token,
        title: title.trim() || null,
        body,
        category: p.purpose === "draft" ? "adoption" : "reference",
        confirmed: true,
      });
      if (n !== version.current) return;
      clear();
      await retained();
    }, true);
  }
  const disabled = !enabled || busy || uncertain;
  return (
    <section className="panel">
      <small>這一次的片刻 · 合成測試</small>
      {editing && (
        <>
          {editing.purge ? (
            <>
              <h2>只清除這版舊回答？</h2>
              <small>
                {new Date(editing.purge.at).toLocaleString("zh-TW")}
              </small>
              <p className="a-prose">{editing.purge.text}</p>
              <p>
                清除後無法復原。保留版本、摘要與清除紀錄。原題和目前回答不變。
              </p>
              <button
                disabled={disabled}
                onClick={() =>
                  changeAnswer(editing.row, null, editing.purge?.id)
                }
              >
                確認清除這一版
              </button>
            </>
          ) : (
            <>
              <h2>
                {editing.body === null ? "移除這組問答？" : "更正我的回答"}
              </h2>
              <p>{editing.row.question ?? "原問題已失效"}</p>
              <p className="a-prose">{editing.row.answer}</p>
              {editing.body !== null && (
                <label>
                  更正後的回答
                  <textarea
                    disabled={disabled || editing.review}
                    value={editing.body}
                    onChange={(e) =>
                      selectEdit({ ...editing, body: e.target.value })
                    }
                  />
                </label>
              )}
              <p>
                {editing.body === null
                  ? "將清除問題及全部 " +
                    editing.row.impact.versions +
                    " 版回答的原文。"
                  : "會保留舊版。"}
                將使 {editing.row.impact.references} 份相關 AI
                參考失效並清除原文。涉及 {editing.row.impact.links}{" "}
                處理解連結。片刻和理解仍保留。
              </p>
              {editing.row.impact.comparisons > 0 && (
                <p>
                  另有 {editing.row.impact.comparisons}{" "}
                  份一起回看的看法會失效，將清除當時分享的內容和 AI
                  原文，只留下你接受的說法。
                </p>
              )}
              {editing.review ? (
                <button
                  disabled={disabled}
                  onClick={() => changeAnswer(editing.row, editing.body)}
                >
                  {editing.body === null
                    ? "確認移除問題與所有回答版本"
                    : "確認保存更正"}
                </button>
              ) : (
                <button
                  disabled={
                    disabled ||
                    editing.body === editing.row.answer ||
                    (editing.body !== null &&
                      (!editing.body.trim() ||
                        new TextEncoder().encode(editing.body).length > 32768))
                  }
                  onClick={() => selectEdit({ ...editing, review: true })}
                >
                  核對這次更正
                </button>
              )}
            </>
          )}
          <button disabled={busy} onClick={() => selectEdit(null)}>
            {uncertain ? "離開核對" : "取消"}
          </button>
        </>
      )}
      {!editing && !pending && (
        <>
          {!historyOnly && (
            <>
              <button
                className="primary"
                disabled={disabled}
                onClick={() => preview("question")}
              >
                陪我想一想
              </button>
              <button disabled={disabled} onClick={() => preview("alternate")}>
                看看另一個角度
              </button>
              <button disabled={disabled} onClick={() => preview("draft")}>
                從這個片刻起草理解
              </button>
            </>
          )}
          {pairs.length > 0 && (
            <details open={saved} onToggle={(e) => show(e.currentTarget.open)}>
              <summary>已留的問答 · {pairs.length}</summary>
              {pairs.map((row) => (
                <article key={row.id}>
                  <small>
                    {row.current ? "目前片刻" : "更正前的片刻"} ·{" "}
                    {new Date(row.at).toLocaleString("zh-TW")}
                  </small>
                  <h3>{row.question ?? "舊依據已失效，AI 原文已清除"}</h3>
                  <p className="a-prose">{row.answer}</p>
                  {row.impact.older.length > 0 && (
                    <details>
                      <summary>
                        更正前的回答 · {row.impact.older.length}
                      </summary>
                      {row.impact.older.map((old) => (
                        <div key={old.id}>
                          <small>
                            {new Date(old.at).toLocaleString("zh-TW")}
                          </small>
                          <p className="a-prose">{old.text}</p>
                          <button
                            disabled={disabled}
                            onClick={() =>
                              selectEdit({
                                row,
                                body: null,
                                purge: old,
                                review: true,
                              })
                            }
                          >
                            清除這版舊回答
                          </button>
                        </div>
                      ))}
                    </details>
                  )}
                  {row.current && (
                    <button
                      disabled={disabled}
                      onClick={() =>
                        selectEdit({ row, body: row.answer, review: false })
                      }
                    >
                      更正我的回答
                    </button>
                  )}
                  <button
                    disabled={disabled}
                    onClick={() =>
                      selectEdit({ row, body: null, review: true })
                    }
                  >
                    移除這組問答
                  </button>
                  {!historyOnly && row.current && row.question && (
                    <button
                      disabled={disabled}
                      onClick={() => preview("feedback", { answer: row.id })}
                    >
                      根據這份問答，再陪我想想
                    </button>
                  )}
                </article>
              ))}
            </details>
          )}
        </>
      )}
      {pending && !result && (
        <>
          <h2>查看這次與 AI 分享的內容</h2>
          <p>
            {purposes[pending.purpose]} · {pending.provider} · {pending.model}
          </p>
          <SharingDetails revision={pending.revision} prompt={pending.prompt} />
          {pending.sections.map((s) => (
            <article key={s.field}>
              <h3>
                {s.author === "user" ? "本人" : "AI"} · {fields[s.field]}
              </h3>
              <p className="a-prose">{s.text}</p>
            </article>
          ))}
          <details>
            <summary>完整請求與目的地</summary>
            <p>{pending.endpoint}</p>
            <p className="a-prose">{pending.body}</p>
          </details>
          {!uncertain && (
            <button
              disabled={disabled}
              className="primary"
              onClick={() => send(pending)}
            >
              確認合成內容與已授權額度，同意這次送出
            </button>
          )}
          <button onClick={clear}>
            {busy || uncertain ? "離開這次對話" : "先不分享"}
          </button>
        </>
      )}
      {pending && result && (
        <>
          <small>這次的 AI 參考</small>
          {result.decision && <h2>{decisions[result.decision]}</h2>}
          <h2>{result.text}</h2>
          {result.interpretation && (
            <p>一個暫時的解釋 · {result.interpretation}</p>
          )}
          <p>還不確定的地方 · {result.uncertainty}</p>
          {result.citations.map((c, i) => (
            <blockquote key={i}>
              {fields[c.field]}「{c.quote}」
            </blockquote>
          ))}
          {!compose && !answer && !supplement && (
            <>
              <p>
                跳過或拒絕會清除這版 AI
                原文，只保留決定與摘要到片刻刪除。離開不會記為拒絕。
              </p>
              <button
                disabled={disabled}
                onClick={() => decide(pending, false)}
              >
                拒絕並清除這版 AI 內容
              </button>
            </>
          )}
          {pending.purpose === "question" && (
            <>
              <label>
                我的回答
                <textarea
                  disabled={disabled}
                  value={answer}
                  rows={4}
                  onChange={(e) => write(e.target.value)}
                />
              </label>
              <button
                className="primary"
                disabled={disabled || !answer.trim()}
                onClick={() => save(pending)}
              >
                保存原問題和我的回答
              </button>
              {!answer && (
                <button
                  disabled={disabled}
                  onClick={() => decide(pending, true)}
                >
                  跳過這個問題
                </button>
              )}
            </>
          )}
          {pending.purpose === "feedback" && !compose && (
            <>
              <button
                disabled={disabled}
                onClick={() => say("可以先留著這個想法，寫下自己的理解。")}
              >
                有點像，繼續想想
              </button>
              <button disabled={disabled} onClick={() => add("")}>
                不太像，我想補充
              </button>
              {supplement !== null && (
                <>
                  <label>
                    我的補充
                    <textarea
                      disabled={disabled}
                      value={supplement}
                      onChange={(e) => add(e.target.value)}
                    />
                  </label>
                  <button
                    disabled={disabled || !supplement.trim()}
                    onClick={() =>
                      preview("counterexample", {
                        observation: pending.token,
                        supplement,
                      })
                    }
                  >
                    查看這次補充會分享的內容
                  </button>
                </>
              )}
              <button disabled={disabled} onClick={clear}>
                目前仍然不知道
              </button>
            </>
          )}
          {pending.purpose === "draft" && !compose && (
            <>
              <p>這是 AI 起草的文字，尚未保存。</p>
              <button disabled={disabled} onClick={() => adopt(pending, true)}>
                採用這份草稿
              </button>
              <button
                disabled={disabled}
                onClick={() => {
                  clear();
                  ownDraft("", "");
                }}
              >
                從空白自己寫
              </button>
            </>
          )}
          {pending.purpose !== "question" &&
            pending.purpose !== "draft" &&
            !compose && (
              <button disabled={disabled} onClick={() => edit(true)}>
                寫下理解，選擇要保留的參考
              </button>
            )}
          {compose && (
            <>
              <label>
                理解名稱（選填）
                <input
                  disabled={disabled}
                  value={title}
                  onChange={(e) => name(e.target.value)}
                />
              </label>
              <label>
                我的理解
                <textarea
                  rows={5}
                  disabled={disabled}
                  value={body}
                  onChange={(e) => update(e.target.value)}
                />
              </label>
              {pending.purpose === "draft" ? (
                <>
                  <small>
                    {body === result.text
                      ? "採用 AI 起草原文"
                      : "本人修改 AI 起草內容"}
                  </small>
                  <button
                    disabled={disabled}
                    onClick={() => adopt(pending, false)}
                  >
                    復原採用，回到空白
                  </button>
                </>
              ) : (
                <>
                  <button
                    aria-expanded={options}
                    disabled={disabled}
                    onClick={() => {
                      if (options) choose(false);
                      reveal(!options);
                    }}
                  >
                    {options
                      ? selected
                        ? "收起並取消保留"
                        : "收起保留選項"
                      : "展開 AI 參考保留選項"}
                  </button>
                  {options && (
                    <>
                      <label>
                        <input
                          type="checkbox"
                          checked={selected}
                          disabled={disabled}
                          onChange={(e) => choose(e.target.checked)}
                        />
                        我已查看上方的 AI 原文與出處，一併保留這一則參考
                      </label>
                      <p>只供日後閱讀，不代表接受解釋或同意再次分享。</p>
                    </>
                  )}
                </>
              )}
              <button
                disabled={
                  disabled ||
                  !body.trim() ||
                  new TextEncoder().encode(title.trim()).length > 256 ||
                  new TextEncoder().encode(body).length > 32768
                }
                onClick={() => retain(pending)}
              >
                {pending.purpose === "draft"
                  ? "保存理解與起草來源"
                  : selected
                    ? "保存理解與這一則 AI 參考"
                    : "只帶我的理解到編輯器"}
              </button>
            </>
          )}
          <button
            disabled={busy}
            onClick={() => {
              clear();
              write("");
            }}
          >
            結束對話，清除未存內容
          </button>
        </>
      )}
      {busy && <p role="status">正在核對這次內容…</p>}
      {message && (!editing || uncertain) && <p role="status">{message}</p>}
    </section>
  );
}
