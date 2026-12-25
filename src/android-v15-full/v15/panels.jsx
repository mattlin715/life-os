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

export function panel(root, content, cancel = "上一頁") {
  return new Promise((resolve, reject) => {
    const node = document.createElement("dialog");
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
        <div className="stack">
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
export function ask(root, title, description, label) {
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
    "取消",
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
export function settings(root, prefs, expand) {
  return panel(root, (done) => (
    <>
      <PrivateTools mode="credentials" />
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
export function language(root, value) {
  return panel(root, (done) => (
    <Settings
      page="language"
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

export function previewReview(
  root,
  moments,
  ideas,
  canCompare,
  canAsk,
  reviewEnabled,
) {
  const single = moments.length === 1 && ideas.length === 0;
  return panel(
    root,
    (done) => (
      <>
        <h2>這次一起看的內容</h2>
        <p className="setting-note">
          {single
            ? "只選了這個片刻。你可以自己寫，或先查看與 AI 分享的內容。"
            : canCompare
              ? "這是兩件不同的事嗎？可以先看看原話，再決定是否比較。"
              : canAsk
                ? "可以帶著這次的選取問一個問題。理解只代表你的看法，不算另一件事。"
                : reviewEnabled
                  ? "這次只在本機回看。請選至多 32 項，移除已略過、暫放、AI 協作或出處已變動的內容，再一起看。"
                  : "這次只在本機回看，沒有送給 AI。目前只能與 AI 分享單一片刻。"}
        </p>
        {moments.length > 0 && (
          <section>
            <h3>片刻 · {moments.length}</h3>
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
            <h3>我的理解 · {ideas.length}</h3>
            {ideas.map((i) => (
              <article key={i.id} className="review-item">
                <strong>{i.title}</strong>
                <p>{i.text}</p>
              </article>
            ))}
            <small>
              一起看的理解只在本次開啟期間列為參考，重新開啟後只保留片刻出處。
            </small>
          </section>
        )}
        {canCompare && (
          <button className="primary" onClick={() => done({ compare: true })}>
            是兩件不同的事，查看分享內容
          </button>
        )}
        {canAsk && moments.length >= 3 && !ideas.length && (
          <>
            <button onClick={() => done({ timeline: "recurrence" })}>
              看看有沒有重複的情境
            </button>
            <button onClick={() => done({ timeline: "change" })}>
              看看不同時候的變化
            </button>
          </>
        )}
        {canAsk && (
          <button
            className={canCompare ? "" : "primary"}
            onClick={() => done({ perspective: true })}
          >
            {ideas.length ? "帶著觀點提問" : "只問一個問題"}
          </button>
        )}
        {single && (
          <button className="primary" onClick={() => done({ question: true })}>
            查看這次與 AI 分享的內容
          </button>
        )}
        {moments.length > 0 ? (
          <button
            className={single || canAsk ? "" : "primary"}
            onClick={() => done({ target: null })}
          >
            自己寫一份理解
          </button>
        ) : (
          <p className="setting-note">
            可以選一份理解來修改。要另寫一份，請先選一個片刻。
          </p>
        )}
        {ideas.map((i) => (
          <button key={i.id} onClick={() => done({ target: i.id })}>
            修改「{i.title}」
          </button>
        ))}
      </>
    ),
    "返回選取",
  );
}
