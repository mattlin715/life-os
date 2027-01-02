import { withAiProgress } from "./aiProgress.mjs";
import React, { useState } from "react";
import { answers, call } from "./records";
import { reviewText } from "./reviewText";
import { matchesDisclosure } from "./reviewPacket";

export const comparison = (action, data = {}) =>
  call("comparison", { request: { action, ...data } });

function titles(t) {
  return { recurrence: t.recurring, change: t.changes };
}
function TimelineChoice({ moments, rows, range, timeline, done, t }) {
  const [picked, setPicked] = useState([]);
  const [confirmed, setConfirmed] = useState(false);
  const selected = rows.flat().filter((a) => picked.includes(a.id));
  const days = new Set(moments.map((m) => m.iso));
  const enough = new Set(selected.map((a) => a.revision)).size >= 2;
  const offset = -new Date().getTimezoneOffset();
  const issue =
    days.size < 2
      ? t.separateDays
      : moments.some((m) => m.iso < range.from || m.iso > range.to)
        ? t.outOfRange
        : !enough
            ? t.minimum
            : "";
  return (
    <>
      <h2>{titles(t)[timeline]}</h2>
      <p>
        {range.from} – {range.to}（UTC {offset >= 0 ? "+" : ""}
        {offset / 60}）
      </p>
      <small>{t.limits}</small>
      {moments.map((m, i) => (
        <section key={m.id} className="review-item">
          <strong>
            {t.moment} {i + 1} · {m.iso}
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
            <small>{t.noAnswer}</small>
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
          {t.related}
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
        {t.proceed}
      </button>
    </>
  );
}

function sourceLabel(sources, i, locale) {
  const source = sources[i];
  const parent = source.parent;
  const number = parent
    ? sources.findIndex((s) => (s.pin?.revision ?? s.revision) === parent) + 1
    : i + 1;
  const moment = reviewText(locale).moment + " " + number;
  const label = !parent
    ? moment
    : locale === "en"
      ? "Your answer to moment " + number
      : locale === "ja"
        ? moment + " への本人の回答"
        : moment + " 的本人回答";
  return label + " · " + new Date(source.at).toLocaleDateString(locale);
}
function Observation({ reply, sources, locale }) {
  const t = reviewText(locale);
  return (
    <>
      <p>{reply.observation}</p>
      {reply.citations.map((c, i) => (
        <section className="review-item" key={c.alias}>
          <strong>
            {reply.result === "tension"
              ? i === 0
                ? t.first
                : t.second
              : sourceLabel(sources, i, locale) + " · " + t[c.role]}
          </strong>
          <blockquote>{c.quote}</blockquote>
        </section>
      ))}
      <h3>{t.possible}</h3>
      <p>{reply.hypothesis}</p>
      <h3>{t.alternative}</h3>
      <p>{reply.alternative}</p>
      <h3>{t.unknown}</h3>
      <p>{reply.unknown}</p>
      <small>{reply.basis}</small>
    </>
  );
}

function Edit({ initial, done, button, t }) {
  const [body, setBody] = useState(initial);
  return (
    <>
      <label>
        {t.wording}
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
  locale = "zh-TW",
) {
  const t = reviewText(locale);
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
          <TimelineChoice {...{ moments, rows, range, timeline, done, t }} />
        ),
        t.back,
        locale,
      );
      if (stopped || !selection) return;
      items.push(
        ...selection.selected.map((a) => ({
          id: a.record,
          revision: a.id,
          text: a.answer,
        })),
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
      locale,
    });
    if (!send || stopped) return;
    const reply = await withAiProgress(root, "send", () =>
      call("comparison_send", { token, confirmed: true }),
    );
    if (stopped) return;
    clearTimeout(timer);
    timer = window.setTimeout(
      cancel,
      Math.max(0, 86400000 - (performance.now() - opened)),
    );
    if (perspective) {
      if (reply.result !== "question") return t.noQuestion;
      const next = await panel(
        root,
        (done) => (
          <>
            <h2>{t.reflect}</h2>
            {packet.offline && <small>{t.offline}</small>}
            <p>{reply.question}</p>
            <small>{t.temporary}</small>
            {moments.length > 0 && (
              <button
                className="primary"
                onClick={() => done({ write: true, target: null })}
              >
                {t.write}
              </button>
            )}
            {ideas.map((i) => (
              <button
                key={i.id}
                onClick={() => done({ write: true, target: i.id })}
              >
                {t.edit}「{i.title}」
              </button>
            ))}
            <button onClick={() => done("reject")}>{t.reject}</button>
          </>
        ),
        t.back,
        locale,
      );
      if (stopped || !next) return;
      if (next === "reject") {
        await comparison("reject", { token, confirmed: true });
        return t.refusedQuestion;
      }
      return next;
    }
    if (reply.result !== (timeline || "tension"))
      return timeline ? t.insufficient : t.none;
    const action = await panel(
      root,
      (done) => (
        <>
          <h2>{titles(t)[timeline] || t.difference}</h2>
          {packet.offline && <small>{t.offline}</small>}
          <Observation locale={locale} reply={reply} sources={packet.sources} />
          <p>{t.consequence}</p>
          <button className="primary" onClick={() => done("accept")}>
            {t.accept}
          </button>
          <button onClick={() => done("edit")}>{t.rewrite}</button>
          <button onClick={() => done("reject")}>{t.reject}</button>
        </>
      ),
      t.later,
      locale,
    );
    if (!action || stopped) return;
    if (action === "reject") {
      await comparison("reject", { token, confirmed: true });
      return t.rejected;
    }
    const body =
      action === "edit"
        ? await panel(
            root,
            (done) => (
              <Edit
                t={t}
                initial={reply.hypothesis}
                done={done}
                button={t.acceptEdited}
              />
            ),
            t.cancel,
            locale,
          )
        : reply.hypothesis;
    if (!body || stopped) return;
    await comparison("accept", { token, body, confirmed: true });
    return t.saved;
  } finally {
    clearTimeout(timer);
    document.removeEventListener("visibilitychange", hide);
    window.removeEventListener("pagehide", cancel);
    window.removeEventListener("popstate", cancel);
    if (token) await comparison("cancel", { token }).catch(() => {});
  }
}

export async function history(root, panel, ask, enabled, locale = "zh-TW") {
  const t = reviewText(locale);
  for (;;) {
    const rows = await comparison("list");
    const pick = await panel(
      root,
      (done) => (
        <>
          <h2>{t.history}</h2>
          {!rows.length && <p>{t.empty}</p>}
          {rows.map((h) => (
            <article key={h.id} className="stack review-item">
              <h3>{h.state === "current" ? t.accepted : t.invalidated}</h3>
              <small>{titles(t)[h.purpose.replace("_review", "")]}</small>
              <p>{h.body}</p>
              <small>
                {h.author === "ai_accepted" ? t.byAI : t.byMe} ·{" "}
                {new Date(h.reviewed * 1000).toLocaleDateString(locale)}
              </small>
              {h.original ? (
                <details>
                  <summary>{t.original}</summary>
                  <Observation
                    locale={locale}
                    reply={h.original}
                    sources={h.dates}
                  />
                  <small>{h.model}</small>
                </details>
              ) : (
                <p>{t.cleared}</p>
              )}
              {h.versions.map((v) => (
                <details key={v.revision}>
                  <summary>
                    {locale === "en"
                      ? "Version " + v.seq
                      : "第 " + v.seq + " 版"}
                  </summary>
                  <p>{v.body ?? t.pastCleared}</p>
                  {v.body && (
                    <button onClick={() => done({ h, v, action: "purge" })}>
                      {t.purge}
                    </button>
                  )}
                </details>
              ))}
              {enabled && h.original && (
                <button onClick={() => done({ h, action: "edit" })}>
                  {t.revise}
                </button>
              )}
              <button onClick={() => done({ h, action: "remove" })}>
                {t.remove}
              </button>
            </article>
          ))}
        </>
      ),
      t.previous,
      locale,
    );
    if (!pick) return;
    const { h, v, action } = pick;
    const data = { id: h.id, head: h.head, confirmed: true };
    if (action === "edit") {
      data.body = await panel(
        root,
        (done) => (
          <Edit t={t} initial={h.body} done={done} button={t.saveVersion} />
        ),
        t.cancel,
        locale,
      );
      if (!data.body) continue;
    } else {
      if (v) data.revision = v.revision;
      if (
        !(await ask(
          root,
          v ? t.purgeTitle : t.removeTitle,
          v ? t.purgeHint : t.removeHint,
          v ? t.purgeYes : t.removeYes,
          t.cancel,
          locale,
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
  { draft, timeline, perspective, selection, dialogue, locale = "zh-TW" },
) {
  const t = reviewText(locale);
  const purpose = draft
    ? "view_draft"
    : perspective
      ? "perspective_question"
      : timeline
        ? timeline + "_review"
        : "tension_review";
  if (!matchesDisclosure(packet, items, purpose, selection?.window, dialogue)) {
    throw new Error("core_comparison_changed");
  }
  const views = packet.sources.filter(s=>s.pin.id.startsWith("u_")).length;
  const count = packet.sources.filter(s=>!s.parent && !s.pin.id.startsWith("u_")).length;
  const description = dialogue
    ? (views ? "對照原句中的不同說法。理解只代表當時的看法。" : perspective ? "一起看看這些片刻的具體差異。" : "對照這兩件獨立片刻的具體差異。")
    : draft
    ? t.draftPurpose
    : perspective
      ? t.oneQuestion
      : timeline
        ? titles(t)[timeline] +
          " · " +
          selection.window.from +
          " – " +
          selection.window.through
        : t.tension;
  return panel(
    root,
    (done) => (
      <>
        <h2>{t.sharing}</h2>
        <p>{description}</p>
        {dialogue && <>
          <strong>第 {dialogue.round} 輪</strong>
          <p data-share-count>這次將分享 {[
            count && count+" 個片刻", views && views+" 份理解",
            dialogue.notes.length && dialogue.notes.length+" 則本人補充"
          ].filter(Boolean).join("、")}。內容越多、輪次越多，可能消耗越多 AI 服務額度。</p>
          <small>每輪單獨確認。補充只用來釐清，不會回送先前的 AI 回覆。送出後無法撤回。</small>
          {dialogue.notes.map((note,i)=><article key={i} className="review-item"><strong>本人這次的補充</strong><p data-dialogue-note="" dir="auto">{note}</p></article>)}
        </>}
        <small>
          {packet.offline ? t.offline : "Google Gemini"} · {packet.model}
        </small>
        {packet.sources.map((source, i) => (
          <article key={source.alias} className="review-item">
            <strong>
              {timeline
                ? sourceLabel(packet.sources, i, locale)
                : new Date(source.at).toLocaleDateString(locale) +
                  " · " +
                  (source.pin.id.startsWith("u_") ? t.ownView : t.ownMoment)}
            </strong>
            <p dir="auto">{source.body}</p>
          </article>
        ))}
        <details>
          <summary>{t.full}</summary>
          <p dir="ltr" style={{ overflowWrap: "anywhere" }}>
            {packet.body}
          </p>
        </details>
        <details className="sharing-details">
          <summary>{t.terms}</summary>
          <div className="stack">
            <p>{packet.offline ? t.simulation : t.policy}</p>
            <small>
              {t.versions}{" "}
              {packet.sources.map((s) => s.pin.revision).join("、")} ·{" "}
              {packet.purpose} · {dialogue ? packet.protocol : 1}
            </small>
          </div>
        </details>
        <button className="primary" onClick={() => done(true)}>
          {packet.offline ? t.confirmOffline : dialogue ? "確認送出" : t.confirm}
        </button>
      </>
    ),
    draft ? t.cancel : dialogue && !packet.offline ? "返回調整" : t.back,
    locale,
  );
}
