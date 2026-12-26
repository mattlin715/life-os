import React, { useState } from "react";
import { answers, call } from "./records";
import { SharingDetails } from "../SharingDetails";

export const comparison = (action, data = {}) =>
  call("comparison", { request: { action, ...data } });

const titles = { recurrence: "重複的情境", change: "不同時候的變化" };
const roles = { support: "支持", counter: "反例", neutral: "無法判斷" };
function TimelineChoice({ moments, rows, range, timeline, done }) {
  const [picked, setPicked] = useState([]);
  const [confirmed, setConfirmed] = useState(false);
  const selected = rows.flat().filter((a) => picked.includes(a.id));
  const days = new Set(moments.map((m) => m.iso));
  const enough = new Set(selected.map((a) => a.revision)).size >= 2;
  const offset = -new Date().getTimezoneOffset();
  const issue =
    days.size < 2
      ? "需要不同日期的片刻。"
      : moments.some((m) => m.iso < range.from || m.iso > range.to)
        ? "有片刻不在這段時間內，請返回調整日期或選取。"
        : moments.length + selected.length > 32
          ? "片刻和回答合計最多 32 項。"
          : !enough
            ? "至少要在兩個不同片刻各勾選一則相關的本人回答。"
            : "";
  return (
    <>
      <h2>{titles[timeline]}</h2>
      <p>
        {range.from} 至 {range.to}（UTC {offset >= 0 ? "+" : ""}
        {offset / 60}）
      </p>
      <small>
        只分享所選片刻和你勾選的回答。不同版本、分段或重述都算同一件事。
      </small>
      {moments.map((m, i) => (
        <section key={m.id} className="review-item">
          <strong>
            片刻 {i + 1} · {m.iso}
          </strong>
          <p>{m.text}</p>
          {rows[i].length ? (
            rows[i].map((a) => (
              <label className="check" key={a.id}>
                <input
                  type="checkbox"
                  checked={picked.includes(a.id)}
                  onChange={(e) => {
                    setConfirmed(false);
                    setPicked(
                      e.target.checked
                        ? [...picked, a.id]
                        : picked.filter((id) => id !== a.id),
                    );
                  }}
                />
                {a.answer}
              </label>
            ))
          ) : (
            <small>這個版本沒有可選的回答。</small>
          )}
        </section>
      ))}
      {issue ? (
        <p role="status">{issue}</p>
      ) : (
        <label className="check">
          <input
            type="checkbox"
            checked={confirmed}
            onChange={(e) => setConfirmed(e.target.checked)}
          />
          這些片刻是不同的事，勾選的回答和這次回看有關
        </label>
      )}
      <button
        className="primary"
        disabled={!!issue || !confirmed}
        onClick={() =>
          done({
            selected,
            window: {
              from: range.from,
              through: range.to,
              offset_minutes: offset,
              relevant: true,
            },
          })
        }
      >
        查看分享內容
      </button>
    </>
  );
}

function sourceLabel(sources, i) {
  const source = sources[i];
  const parent = source.parent;
  const number = parent
    ? sources.findIndex((s) => (s.pin?.revision ?? s.revision) === parent) + 1
    : i + 1;
  return (
    "片刻 " +
    number +
    (parent ? " 的本人回答" : "") +
    " · " +
    new Date(source.at).toLocaleDateString("zh-TW")
  );
}

function Observation({ reply, sources }) {
  return (
    <>
      <p>{reply.observation}</p>
      {reply.citations.map((c, i) => (
        <section className="review-item" key={c.alias}>
          <strong>
            {reply.result === "tension"
              ? i === 0
                ? "第一個片刻"
                : "另一個片刻"
              : sourceLabel(sources, i) + " · " + roles[c.role]}
          </strong>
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

export async function compareMoments(
  root,
  panel,
  moments,
  ideas,
  perspective,
  timeline,
  range,
) {
  const items = [...moments, ...ideas];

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
    let selection;
    if (timeline) {
      const rows = [];
      for (const m of moments) {
        rows.push(
          (await answers(m)).filter(
            (a) => a.current && a.question && a.revision === m.revision,
          ),
        );
        if (stopped) return;
      }
      selection = await panel(
        root,
        (done) => (
          <TimelineChoice {...{ moments, rows, range, timeline, done }} />
        ),
        "返回選取",
      );
      if (stopped || !selection) return;
      items.push(
        ...selection.selected.map((a) => ({ id: a.record, revision: a.id })),
      );
    }
    const opened = performance.now();
    const packet = await comparison(
      timeline || (perspective ? "perspective" : "preview"),
      {
        ...(timeline ? { window: selection.window } : {}),
        ...(perspective ? {} : { independent: true }),
        pins: items.map(({ id, revision }) => ({ id, revision })),
      },
    );
    token = packet.token;
    if (stopped) return;
    timer = window.setTimeout(
      cancel,
      Math.max(0, packet.expiresIn * 1000 - (performance.now() - opened)),
    );
    const send = await disclose(root, panel, packet, items, {
      timeline,
      perspective,
      moments,
      selection,
    });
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
    if (reply.result !== (timeline || "tension"))
      return timeline
        ? "這次還沒有足夠的依據，可以繼續自己寫。"
        : "這次還看不出明確差異，可以繼續自己寫。";
    const action = await panel(
      root,
      (done) => (
        <>
          <h2>{titles[timeline] || "這兩個片刻，哪裡不一樣？"}</h2>
          {packet.offline && <small>離線示例，沒有外送。</small>}
          <Observation reply={reply} sources={packet.sources} />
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
    return "已留下。可在片刻列表的「一起回看的看法」查看。";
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
        <h2>一起回看的看法</h2>
        {!rows.length && <p>還沒有留下看法。</p>}
        {rows.map((h) => (
          <article key={h.id} className="stack review-item">
            <h3>
              {h.state === "current"
                ? "我接受的看法"
                : "依據已變動，這個看法已失效"}
            </h3>
            <small>{titles[h.purpose.replace("_review", "")]}</small>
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
                <Observation reply={h.original} sources={h.dates} />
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

export function disclose(
  root,
  panel,
  packet,
  items,
  { draft, timeline, perspective, moments, selection },
) {
  return panel(
    root,
    (done) => (
      <>
        <h2>這次與 AI 分享的內容</h2>
        <p>
          {draft
            ? "只協助起草。不傳送編輯中的文字。採用後仍須另按保存，才會記下理解和起草出處。"
            : timeline
              ? titles[timeline] +
                " · " +
                selection.window.from +
                " 至 " +
                selection.window.through
              : perspective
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
              {draft
                ? new Date(source.at).toLocaleDateString("zh-TW") +
                  (source.pin.id.startsWith("u_")
                    ? " · 本人觀點"
                    : " · 本人記錄")
                : timeline
                  ? sourceLabel(packet.sources, i)
                  : i < moments.length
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
          versionLabel="分享內容版本"
          revision={items.map((m) => m.revision).join("、")}
          prompt={packet.purpose + " · 1"}
        />
        <button className="primary" onClick={() => done(true)}>
          {packet.offline ? "確認合成內容，查看離線示例" : "同意分享並一起看看"}
        </button>
      </>
    ),
    draft ? "取消" : "返回選取",
  );
}
