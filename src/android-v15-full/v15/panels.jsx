import { wrapProse } from "./longText.mjs";
import { reviewText } from "./reviewText";
import { SharingDetails } from "../SharingDetails";
// Native-only confirmations and disclosures. Keep these out of the page flow.
import React, { useState } from "react";
import { createRoot } from "react-dom/client";
import { PrivateTools } from "../PrivateTools";
import { Settings } from "../Settings";
import { MomentTags } from "../MomentTags";
import { Results } from "../../android-v15-a/Results";
import { Companion } from "../Companion";
import { SourceReview } from "../../android-v15-a/SourceReview";
import { client } from "../../android-v15-a/client";
import { call as coreCall } from "./records";
import {
  DISCUSSION_REMINDER_LABEL,
  EXTERNAL_CHAT_CLIPBOARD_NOTICE,
  EXTERNAL_CHAT_PRIVACY_NOTICE,
  formatDiscussionText,
} from "./externalChat";

export function panel(root, content, cancel = "上一頁", locale = "zh-TW") {
  return new Promise((resolve, reject) => {
    const node = document.createElement("dialog");
    node.lang = locale;
    root.append(node);
    const react = createRoot(node);
    let settled = false;
    function finish(value) {
      if (settled) return;
      settled = true;
      node.close();
      react.unmount();
      node.remove();
      resolve(value);
    }
    node.oncancel = (event) => {
      event.preventDefault();
      finish(null);
    };
    node.onclose = () => finish(null);
    try {
      react.render(
        <div className="stack" ref={wrapProse}>
          {content(finish)}
          <button onClick={() => finish(null)}>{cancel}</button>
        </div>,
      );
      node.showModal();
    } catch (error) {
      react.unmount();
      node.remove();
      reject(error);
    }
  });
}
export function ask(root, title, description, label, cancel = "取消", locale) {
  return panel(
    root,
    (done) => (
      <>
        <h2>{title}</h2>
        <p>{description}</p>
        <button className="primary" onClick={() => done(true)}>
          {label}
        </button>
      </>
    ),
    cancel,
    locale,
  );
}
export function review(root, change) {
  return panel(
    root,
    (done) => (
      <SourceReview change={change} store={client} accept={() => done(true)} />
    ),
    "取消",
  );
}
export function authorize(root, p) {
  return panel(
    root,
    (done) => (
      <>
        <h2>查看這次與 AI 分享的內容</h2>
        <p>
          {
            {
              question: "陪我想一想",
              feedback: "帶著回答，再一起看看",
              counterexample: "我想補充",
              alternate: "看看另一個角度",
              draft: "試試 AI 協助起草",
            }[p.purpose]
          }{" "}
          · {p.provider} · {p.model}
        </p>
        {p.purpose === "question" && (
          <p>這次提問也會請 AI 提供可選的思考方向，不另送出請求，也不會代填回答。</p>
        )}
        <small>這次將分享 {p.sections.filter(s=>s.field==="moment").length} 個片刻
          {p.sections.length>1 ? "和下方列出的問答內容" : ""}。內容越多，可能使用越多 AI 服務額度。</small>
        <SharingDetails revision={p.revision} prompt={p.prompt} />
        {p.sections.map((s) => (
          <article key={s.field}>
            <h3>
              {s.author === "user" ? "本人" : "AI"} ·{" "}
              {
                {
                  moment: "片刻",
                  answer: "回答",
                  question: "問題",
                  observation: "原觀察",
                  interpretation: "暫時解釋",
                  supplement: "補充",
                }[s.field]
              }
            </h3>
            <p>{s.text}</p>
          </article>
        ))}
        <details>
          <summary>完整請求與目的地</summary>
          <p>{p.endpoint}</p>
          <p>{p.body}</p>
        </details>
        <button className="primary" onClick={() => done(true)}>
          確認合成內容與已授權額度，同意這次送出
        </button>
      </>
    ),
    "先不分享",
  );
}
function ReceiptList({ flow, records, done }) {
  const [items, update] = useState(records),
    [busy, wait] = useState(false),
    [message, say] = useState("");
  async function run(f) {
    wait(true);
    try {
      await f();
      update(await client.operations());
    } catch {
      say("結果待核對，沒有自動重送。");
    } finally {
      wait(false);
    }
  }
  return (
    <>
      <Results
        flow={flow}
        operations={items}
        busy={busy}
        run={run}
        open={(o) => done(o.view)}
      />
      {message && <p role="status">{message}</p>}
    </>
  );
}
export async function receipts(root, flow, unknown) {
  const records = await client.operations();
  return panel(root, (done) => (
    <>
      {unknown && (
        <section>
          <h2>保存結果待確認</h2>
          <p>請核對已存內容，不要重送這份草稿。</p>
          <pre>{JSON.stringify(unknown, null, 2)}</pre>
        </section>
      )}
      <ReceiptList flow={flow} records={records} done={done} />
    </>
  ));
}
export function settings(root, prefs, expand, isLab = false) {
  return panel(root, (done) => (
    <>
      <PrivateTools mode="credentials" isLab={isLab} />
      <button onClick={() => done("receipts")}>確認保存結果</button>
      <label>
        <input
          type="checkbox"
          checked={expand}
          onChange={(ev) => done({ expand: ev.currentTarget.checked })}
        />
        寫理解時展開保留選項
      </label>
    </>
  ));
}
export function language(root, value, reviewEnabled) {
  return panel(root, (done) => (
    <Settings
      page="language"
      reviewEnabled={reviewEnabled}
      value={value}
      apply={(p) => done(p)}
      back={() => done(null)}
    />
  ));
}
export function versions(root) {
  return panel(root, () => <PrivateTools mode="versions" />);
}
export function historyPanel(root, moment, enabled, refresh) {
  return panel(root, () => (
    <Companion
      historyOnly
      moment={moment}
      enabled={enabled}
      refresh={refresh}
      expandReferences={false}
      retained={refresh}
      ownDraft={() => {}}
    />
  ));
}
export function terms(root, m) {
  return panel(
    root,
    (done) => (
      <MomentTags mode="edit" id={m.id} revision={m.revision} save={done} />
    ),
    "取消",
  );
}
export function findTerms(root, current) {
  return panel(
    root,
    (done) => (
      <MomentTags
        mode="find"
        current={current}
        apply={(match) => done({ match })}
      />
    ),
    "取消",
  );
}
export function sources(root, state, e, prior) {
  return panel(
    root,
    (done) => (
      <ChooseSources
        rows={state.moments}
        initial={e.sources}
        prior={prior}
        done={done}
      />
    ),
    "取消",
  );
}
function ChooseSources({ rows, initial, prior, done }) {
  const [list, change] = useState(initial);
  // An existing keep has a fixed role, independent of order.
  const hasStart = list.some((m) => m.role === "start");
  function move(i, to) {
    const next = [...list];
    next.splice(to, 0, ...next.splice(i, 1));
    change(next);
  }
  return (
    <>
      <h2>調整這份理解的片刻出處</h2>
      <p className="setting-note">
        只是調整草稿。回到編輯頁保存後，才會變更這份理解。
      </p>
      {list.map((m, i) => (
        <section key={m.id}>
          <h3>
            {(prior ? m.role === "start" : i === 0) ? "起點" : "出處"} ·{" "}
            {m.title}
          </h3>
          <p>{m.text}</p>
          {prior && m.ordinal === undefined && !hasStart && (
            <button
              onClick={() =>
                change(list.map((x) => (x === m ? { ...x, role: "start" } : x)))
              }
            >
              設為起點
            </button>
          )}
          {!prior && i > 0 && (
            <button onClick={() => move(i, 0)}>設為起點</button>
          )}
          {i > 0 && <button onClick={() => move(i, i - 1)}>上移</button>}
          {i < list.length - 1 && (
            <button onClick={() => move(i, i + 1)}>下移</button>
          )}
          <button onClick={() => change(list.filter((x) => x !== m))}>
            移除這筆出處
          </button>
        </section>
      ))}
      {rows
        .filter((m) => !list.some((x) => x.id === m.id))
        .map((m) => (
          <button
            key={m.id}
            disabled={list.length >= 32}
            onClick={() =>
              change([...list, { ...m, role: prior ? "later" : undefined }])
            }
          >
            {m.title}
          </button>
        ))}
      <button
        disabled={!list.length || list.length > 32}
        onClick={() => done(list)}
      >
        套用出處，繼續編輯
      </button>
    </>
  );
}

function ExternalChatExport({ moments, ideas, clarifications }) {
  const initialItems = [
    ...moments.map((m, i) => ({
      key: `m-${m.id}-${i}`,
      kind: "moment",
      label: m.title || `片刻 ${i + 1}`,
      date: m.date,
      text: m.text || "",
    })),
    ...ideas.map((idea, i) => ({
      key: `v-${idea.id}-${i}`,
      kind: "view",
      label: idea.title || `我當時的理解 ${i + 1}`,
      text: idea.text || "",
    })),
    ...clarifications.map((note, i) => ({
      key: `c-${i}`,
      kind: "clarification",
      label: `我的補充 ${i + 1}`,
      text: note || "",
    })),
  ].filter((item) => item.text.trim());
  const [selected, setSelected] = useState(() =>
    Object.fromEntries(initialItems.map((item) => [item.key, true])),
  );
  const [includeReminder, setIncludeReminder] = useState(true);
  const [status, setStatus] = useState("");
  const previewRef = React.useRef(null);
  const chosen = initialItems.filter((item) => selected[item.key]);
  const text = formatDiscussionText(chosen, includeReminder);

  async function copyText() {
    if (!text.trim()) return;
    setStatus("");
    try {
      await coreCall("copy_sensitive", { text, confirmed: true });
      setStatus(
        "已複製討論文字（已標記敏感剪貼簿）。切換到外部聊天工具貼上後，建議記得清除剪貼簿。",
      );
      return;
    } catch {
      // Non-Android / offline review station fallback below.
    }
    try {
      if (navigator.clipboard?.writeText) {
        await navigator.clipboard.writeText(text);
      } else if (previewRef.current) {
        previewRef.current.focus();
        previewRef.current.select();
        document.execCommand("copy");
      }
      setStatus(
        "已複製討論文字。切換到外部聊天工具貼上後，建議記得清除剪貼簿。",
      );
    } catch {
      if (previewRef.current) {
        previewRef.current.focus();
        previewRef.current.select();
      }
      setStatus("無法自動寫入剪貼簿，請直接從上方文字框全選複製。");
    }
  }

  return (
    <>
      <h2>整理成討論文字</h2>
      <p className="setting-note">
        帶去 ChatGPT、Gemini、Grok、Claude 等工具繼續聊。這一步只在裝置本機整理，不會連線或自動開啟外部網站。
      </p>
      <section className="external-chat-notice" data-external-chat-notice="">
        <p>{EXTERNAL_CHAT_PRIVACY_NOTICE}</p>
        <small>{EXTERNAL_CHAT_CLIPBOARD_NOTICE}</small>
      </section>
      <fieldset className="stack">
        <legend>選擇要帶出去的本人文字</legend>
        {initialItems.map((item) => (
          <label className="check" key={item.key}>
            <input
              type="checkbox"
              checked={!!selected[item.key]}
              onChange={(ev) =>
                setSelected((prev) => ({
                  ...prev,
                  [item.key]: ev.currentTarget.checked,
                }))
              }
            />
            <span>
              <strong>
                {item.kind === "moment"
                  ? "片刻"
                  : item.kind === "view"
                    ? "我當時的理解"
                    : "我的補充"}
                {" · "}
                {item.label}
              </strong>
              {item.date ? <small> ({item.date})</small> : null}
            </span>
          </label>
        ))}
        <label className="check">
          <input
            type="checkbox"
            data-external-chat-reminder=""
            checked={includeReminder}
            onChange={(ev) => setIncludeReminder(ev.currentTarget.checked)}
          />
          <span>{DISCUSSION_REMINDER_LABEL}</span>
        </label>
      </fieldset>
      <label className="stack">
        <span>將複製的完整內容預覽</span>
        <textarea
          ref={previewRef}
          readOnly
          rows={8}
          data-external-chat-preview=""
          value={text}
        />
      </label>
      <button className="primary" disabled={!text.trim()} onClick={copyText}>
        複製討論文字
      </button>
      {status && <p role="status">{status}</p>}
    </>
  );
}

export function externalChat(root, moments, ideas, clarifications = []) {
  return panel(
    root,
    () => (
      <ExternalChatExport
        moments={moments}
        ideas={ideas}
        clarifications={clarifications}
      />
    ),
    "關閉",
  );
}

export function previewReview(
  root,
  moments,
  ideas,
  canCompare,
  canAsk,
  reviewEnabled,
  locale,
  canDialogue,
) {
  const single = moments.length === 1 && ideas.length === 0;
  const language = single || !reviewEnabled ? "zh-TW" : locale;
  const t = reviewText(language);
  return panel(
    root,
    (done) => (
      <>
        <h2>{t.selection}</h2>
        <p className="setting-note">
          {canDialogue ? "可以先看 AI 的觀察，並依需要補充多輪。每輪都由你決定要不要送出。" : single
            ? "只選了這個片刻。你可以自己寫，或先查看與 AI 分享的內容。"
            : canCompare
              ? t.compareHint
              : canAsk
                ? t.askHint
                : reviewEnabled
                  ? t.local
                  : "這次只在本機回看，沒有送給 AI。目前只能與 AI 分享單一片刻。"}
        </p>
        {moments.length > 0 && (
          <section>
            <h3>
              {t.moments} · {moments.length}
            </h3>
            {moments.map((m) => (
              <article key={m.id} className="review-item">
                <div>
                  <strong>{m.title}</strong> <small>· {m.date}</small>
                </div>
                <p>{m.text}</p>
              </article>
            ))}
          </section>
        )}
        {ideas.length > 0 && (
          <section>
            <h3>
              {t.ideas} · {ideas.length}
            </h3>
            {ideas.map((i) => (
              <article key={i.id} className="review-item">
                <strong>{i.title}</strong>
                <p>{i.text}</p>
              </article>
            ))}
            <small>{t.context}</small>
          </section>
        )}
        {canCompare && (
          <button className="primary" onClick={() => done({ compare: true })}>
            {t.compare}
          </button>
        )}
        {canDialogue && <button className="primary" onClick={()=>done({dialogue:true})}>
          {ideas.length ? "帶著理解，請 AI 一起看" : moments.length===2 ? "是兩件不同的事，請 AI 一起看" : "帶著這些片刻，請 AI 一起看"}
        </button>}
        {canAsk && moments.length >= 3 && !ideas.length && (
          <>
            <button onClick={() => done({ timeline: "recurrence" })}>
              {t.recurrence}
            </button>
            <button onClick={() => done({ timeline: "change" })}>
              {t.change}
            </button>
          </>
        )}
        {canAsk && (
          <button
            className={canCompare ? "" : "primary"}
            onClick={() => done({ perspective: true })}
          >
            {ideas.length ? t.perspective : t.ask}
          </button>
        )}
        {single && (
          <button className="primary" onClick={() => done({ question: true })}>
            查看這次與 AI 分享的內容
          </button>
        )}
        {moments.length > 0 ? (
          <button
            className={single || canAsk || canDialogue ? "" : "primary"}
            onClick={() => done({ target: null })}
          >
            {t.write}
          </button>
        ) : (
          <p className="setting-note">{t.needsMoment}</p>
        )}
        {ideas.map((i) => (
          <button key={i.id} onClick={() => done({ target: i.id })}>
            {t.edit}「{i.title}」
          </button>
        ))}
        {(moments.length > 0 || ideas.length > 0) && (
          <button onClick={() => done({ externalChat: true })}>
            整理成討論文字
          </button>
        )}
      </>
    ),
    t.back,
    language,
  );
}
