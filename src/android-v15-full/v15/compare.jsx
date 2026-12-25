import React, { useState } from "react";
import { call } from "./records";
import { SharingDetails } from "../SharingDetails";

const comparison = (action, data = {}) =>
  call("comparison", { request: { action, ...data } });

function Observation({ reply }) {
  return (
    <>
      <p>{reply.observation}</p>
      {reply.citations.map((c, i) => (
        <section className="review-item" key={c.alias}>
          <strong>{i === 0 ? "第一個片刻" : "另一個片刻"}</strong>
          <blockquote>{c.quote}</blockquote>
        </section>
      ))}
      <h3>一個可能的解釋</h3>
      <p>{reply.hypothesis}</p>
      <h3>也有別的可能</h3>
      <p>{reply.alternative}</p>
      <h3>還不確定的地方</h3>
      <p>{reply.unknown}</p>
      <small>{reply.basis}</small>
    </>
  );
}

function Edit({ initial, done, button }) {
  const [body, setBody] = useState(initial);
  return (
    <>
      <label>
        我想留下的說法
        <textarea
          value={body}
          rows={4}
          onChange={(e) => setBody(e.target.value)}
        />
      </label>
      <button
        disabled={!body.trim() || body === initial}
        className="primary"
        onClick={() => done(body)}
      >
        {button}
      </button>
    </>
  );
}

export async function compareMoments(root, panel, moments, ideas, perspective) {
  const items = [...moments, ...ideas];
  const opened = performance.now();
  let timer;
  let token,
    stopped = false;
  function cancel() {
    stopped = true;
    root.querySelector("dialog")?.close();
    if (token) void comparison("cancel", { token }).catch(() => {});
  }
  function hide() {
    if (document.hidden) cancel();
  }
  document.addEventListener("visibilitychange", hide);
  window.addEventListener("pagehide", cancel);
  window.addEventListener("popstate", cancel);
  try {
    const packet = await comparison(perspective ? "perspective" : "preview", {
      ...(perspective ? {} : { independent: true }),
      pins: items.map(({ id, revision }) => ({ id, revision })),
    });
    token = packet.token;
    if (stopped) return;
    timer = window.setTimeout(
      cancel,
      Math.max(0, packet.expiresIn * 1000 - (performance.now() - opened)),
    );
    const send = await panel(
      root,
      (done) => (
        <>
          <h2>這次與 AI 分享的內容</h2>
          <p>
            {perspective
              ? "只提一個問題，不比較、不保存問題。"
              : "看看兩個片刻裡有哪些不同，不推論重複或改變。"}
          </p>
          <small>
            {packet.offline ? "離線合成查核 · 不外送" : "Google Gemini"} ·{" "}
            {packet.model}
          </small>
          {packet.sources.map((source, i) => (
            <article key={source.alias} className="review-item">
              <strong>
                {i < moments.length
                  ? items[i].date + " · 本人記錄"
                  : items[i].updated + " · 本人觀點"}
              </strong>
              <p>{source.body}</p>
            </article>
          ))}
          <details>
            <summary>查看完整請求</summary>
            <p style={{ overflowWrap: "anywhere" }}>{packet.body}</p>
          </details>
          <SharingDetails
            revision={items.map((m) => m.revision).join("、")}
            prompt={packet.purpose + " · 1"}
          />
          <button className="primary" onClick={() => done(true)}>
            {packet.offline
              ? "確認合成內容，查看離線示例"
              : "同意分享並一起看看"}
          </button>
        </>
      ),
      "返回選取",
    );
    if (!send || stopped) return;
    const reply = await call("comparison_send", { token, confirmed: true });
    if (stopped) return;
    clearTimeout(timer);
    timer = window.setTimeout(
      cancel,
      Math.max(0, 86400000 - (performance.now() - opened)),
    );
    if (perspective) {
      if (reply.result !== "question")
        return "這次沒有合適的問題，可以繼續自己寫。";
      const next = await panel(
        root,
        (done) => (
          <>
            <h2>一起想想</h2>
            {packet.offline && <small>離線示例，沒有外送。</small>}
            <p>{reply.question}</p>
            <small>離開後不保留這個問題。</small>
            {moments.length > 0 && (
              <button
                className="primary"
                onClick={() => done({ write: true, target: null })}
              >
                自己寫一份理解
              </button>
            )}
            {ideas.map((i) => (
              <button
                key={i.id}
                onClick={() => done({ write: true, target: i.id })}
              >
                修改「{i.title}」
              </button>
            ))}
            <button onClick={() => done("reject")}>不符合，不留下</button>
          </>
        ),
        "返回選取",
      );
      if (stopped || !next) return;
      if (next === "reject") {
        await comparison("reject", { token, confirmed: true });
        return "已拒絕，沒有留下這個問題。";
      }
      return next;
    }
    if (reply.result !== "tension")
      return "這次還看不出明確差異，可以繼續自己寫。";
    const action = await panel(
      root,
      (done) => (
        <>
          <h2>這兩個片刻，哪裡不一樣？</h2>
          {packet.offline && <small>離線示例，沒有外送。</small>}
          <Observation reply={reply} />
          <p>
            這個說法貼近你嗎？接受會在本機留下這次的分享內容、AI
            原文與你接受的說法。之後仍可以更改或刪除。
          </p>
          <button className="primary" onClick={() => done("accept")}>
            接受並留下這個看法
          </button>
          <button onClick={() => done("edit")}>改成自己的說法</button>
          <button onClick={() => done("reject")}>不符合，不留下</button>
        </>
      ),
      "先不決定",
    );
    if (!action || stopped) return;
    if (action === "reject") {
      await comparison("reject", { token, confirmed: true });
      return "已拒絕，沒有留下這次的 AI 內容。";
    }
    const body =
      action === "edit"
        ? await panel(
            root,
            (done) => (
              <Edit
                initial={reply.hypothesis}
                done={done}
                button="接受並留下修改後的說法"
              />
            ),
            "取消",
          )
        : reply.hypothesis;
    if (!body || stopped) return;
    await comparison("accept", { token, body, confirmed: true });
    return "已留下。可在片刻列表的「一起看過的差異」查看。";
  } finally {
    clearTimeout(timer);
    document.removeEventListener("visibilitychange", hide);
    window.removeEventListener("pagehide", cancel);
    window.removeEventListener("popstate", cancel);
    if (token) await comparison("cancel", { token }).catch(() => {});
  }
}

export async function history(root, panel, ask, enabled) {
  for (;;) {
    const rows = await comparison("list");
    const pick = await panel(root, (done) => (
      <>
        <h2>一起看過的差異</h2>
        {!rows.length && <p>還沒有留下看法。</p>}
        {rows.map((h) => (
          <article key={h.id} className="stack review-item">
            <h3>
              {h.state === "current"
                ? "我接受的看法"
                : "依據已變動，這個看法已失效"}
            </h3>
            <p>{h.body}</p>
            <small>
              {h.author === "ai_accepted"
                ? "AI 提出，本人接受"
                : "本人修改後接受"}{" "}
              · {new Date(h.reviewed * 1000).toLocaleDateString()}
            </small>
            {h.original ? (
              <details>
                <summary>當時的出處與 AI 原文</summary>
                <Observation reply={h.original} />
                <small>{h.model}</small>
              </details>
            ) : (
              <p>已清除當時分享的內容與 AI 原件，保留你接受的說法供閱讀。</p>
            )}
            {h.versions.map((v) => (
              <details key={v.revision}>
                <summary>第 {v.seq} 版</summary>
                <p>{v.body ?? "舊版內容已清除。"}</p>
                {v.body && (
                  <button onClick={() => done({ h, v, action: "purge" })}>
                    清除這一版
                  </button>
                )}
              </details>
            ))}
            {enabled && h.original && (
              <button onClick={() => done({ h, action: "edit" })}>
                修改這個看法
              </button>
            )}
            <button onClick={() => done({ h, action: "remove" })}>
              刪除這個看法
            </button>
          </article>
        ))}
      </>
    ));
    if (!pick) return;
    const { h, v, action } = pick;
    const data = { id: h.id, head: h.head, confirmed: true };
    if (action === "edit") {
      data.body = await panel(
        root,
        (done) => <Edit initial={h.body} done={done} button="保存新版本" />,
        "取消",
      );
      if (!data.body) continue;
    } else {
      if (v) data.revision = v.revision;
      if (
        !(await ask(
          root,
          v ? "清除這一版？" : "刪除這個看法？",
          v
            ? "清除指定版本文字，保留版本紀錄與當時 AI 原件。"
            : "同時清除各版、AI 原文與當次分享副本。原本的片刻不受影響。",
          v ? "確認清除" : "確認刪除",
        ))
      )
        continue;
    }
    await comparison(action, data);
  }
}
