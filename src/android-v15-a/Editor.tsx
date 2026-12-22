import React, { useEffect } from "react";
import { SourceReview } from "./SourceReview";
import { changes, type Reviewed } from "./sourceChanges";
import type { AClient, Moment } from "./client";
import { moveSource, valid, type Draft } from "./draft";
import {
  current,
  date,
  excerpt,
  remove,
  sourceOf,
  toggle,
  unchanged,
  type Filter,
  type Library,
} from "./library";
import { Directory } from "./Directory";
import type { Detail } from "./Readers";
import { displayTitle } from "./view";

export type Work = {
  id: string;
  uncertain?: boolean;
  reviewed: Reviewed;
  draft: Draft;
  picking: boolean;
  filter: Filter;
};
export function description({ draft: d, picking }: Work) {
  if (picking)
    return (
      "一起閱讀 · 已選 " +
      (d.kind === "understanding" ? d.sources.length : 0) +
      " 個片刻"
    );
  if (d.kind === "moment")
    return d.linked
      ? "後來的事 · " + displayTitle(d.linked)
      : d.target
        ? "更正片刻"
        : "寫下片刻";
  return d.target ? "修訂理解" : "寫下理解";
}
export function Editor({
  work,
  store,
  inspect,
  data,
  update,
  save,
  discard,
  confirmation,
  open,
  busy,
  canWrite,
  paused,
}: {
  work: Work;
  store: AClient;
  inspect: (d: Detail) => void;
  data: Library;
  update: (w: Work) => void;
  save: () => void;
  discard: () => void;
  confirmation: React.ReactNode;
  open: (m: Moment) => void;
  busy: boolean;
  canWrite: boolean;
  paused: string[];
}) {
  const { draft: d, picking } = work;
  const set = (draft: Draft) => update({ ...work, draft });
  const writing = d.kind === "understanding";
  const body = writing ? d.body : d.content;
  useEffect(() => {
    const keepVisible = () => {
      const input = document.getElementById("a-body");
      if (input && document.activeElement === input)
        input.scrollIntoView({ block: "center" });
    };
    // Text scaling can reflow the editor after the viewport resize has fired.
    const input = document.getElementById("a-body");
    const resize =
      typeof ResizeObserver === "function"
        ? new ResizeObserver(keepVisible)
        : null;
    if (input) {
      resize?.observe(input);
      if (input.parentElement) resize?.observe(input.parentElement);
    }
    window.visualViewport?.addEventListener("resize", keepVisible);
    return () => {
      resize?.disconnect();
      window.visualViewport?.removeEventListener("resize", keepVisible);
    };
  }, [picking]);
  const stale = !work.uncertain && !busy && !current(d, data);
  const pending =
    work.uncertain || busy || stale ? [] : changes(d, data, work.reviewed);
  const same = unchanged(d);
  const modified = !!d.target;
  const heading = writing
    ? picking
      ? "一起閱讀"
      : modified
        ? "調整這份理解"
        : "我現在怎麼想？"
    : d.linked
      ? "後來，發生了什麼？"
      : modified
        ? "更正片刻"
        : "寫下片刻";
  const step = picking ? 1 : writing ? 2 : d.linked ? 3 : 0;
  const selected = writing && (
    <section className="panel a-selected">
      <h2>已選 {d.sources.length}／32</h2>
      {!d.sources.length && <p>勾選想一起讀的片刻。第一個是起點。</p>}
      {pending.map((change) => (
        <SourceReview
          key={change.ref.ordinal + change.stamp}
          change={change}
          store={store}
          accept={() =>
            update({
              ...work,
              reviewed: {
                ...work.reviewed,
                [change.ref.ordinal]: change.stamp,
              },
            })
          }
        />
      ))}
      {d.sources.map((s, i) => {
        const ref = sourceOf(d, s),
          m = data.moments.find((x) => x.id === ref?.source);
        const moved = (j: number) =>
          set({ ...d, sources: moveSource(d.sources, i, j) });
        return (
          <div
            className="chosen"
            key={s.action === "add" ? s.source : s.ordinal}
          >
            <small>
              {i + 1} · {ref?.role === "start" ? "起點" : "出處"}{" "}
              {m && date(m.created_at)}
            </small>
            {!m ? (
              <p>原片刻已移除</p>
            ) : work.uncertain &&
              ref?.source &&
              ref.revision &&
              m.revision !== ref.revision ? (
              <button
                className="link"
                onClick={() =>
                  inspect({ page: "moment", id: m.id, revision: ref.revision })
                }
              >
                查看送出時引用的片刻
              </button>
            ) : m.revision === ref?.revision ? (
              <details>
                <summary>{excerpt(m.content, 42)}</summary>
                <p className="prose">{m.content}</p>
              </details>
            ) : (
              <p>
                {s.action === "keep"
                  ? "保留更正前引用的版本"
                  : "這個片刻已更正，請移除後重新選取。"}
              </p>
            )}
            {!work.uncertain && (
              <div className="tools">
                {d.sources.length > 1 && (
                  <>
                    <button
                      aria-label={"上移第 " + (i + 1) + " 筆"}
                      disabled={!i}
                      onClick={() => moved(i - 1)}
                    >
                      ↑
                    </button>
                    <button
                      aria-label={"下移第 " + (i + 1) + " 筆"}
                      disabled={i === d.sources.length - 1}
                      onClick={() => moved(i + 1)}
                    >
                      ↓
                    </button>
                  </>
                )}
                {!d.target && s.action === "add" && (
                  <label className="check">
                    <input
                      aria-label={"設第 " + (i + 1) + " 筆為起點"}
                      type="radio"
                      name="start"
                      checked={s.role === "start"}
                      onChange={() =>
                        set({
                          ...d,
                          sources: d.sources.map((a, j) =>
                            a.action === "add"
                              ? { ...a, role: j === i ? "start" : "later" }
                              : a,
                          ),
                        })
                      }
                    />
                    起點
                  </label>
                )}
                <button className="link" onClick={() => set(remove(d, i))}>
                  移除選取
                </button>
              </div>
            )}
          </div>
        );
      })}
      {!picking && !work.uncertain && (
        <button onClick={() => update({ ...work, picking: true })}>
          選取其他片刻
        </button>
      )}
    </section>
  );
  return (
    <fieldset disabled={busy}>
      <ol className="steps">
        {["記下", "一起讀", "理解", "後來"].map((s, i) => (
          <li key={s} aria-current={step === i ? "step" : undefined}>
            {i + 1} {s}
          </li>
        ))}
      </ol>
      <h1>{heading}</h1>
      {store.local && d.kind === "moment" && d.target && !work.uncertain && (<p>更正會保留舊版與本人回答，清除舊版查找條件及失效的 AI 參考原文。既有理解仍指向當時的版本。</p>)}
      {!writing && d.linked && (
        <p className="panel">
          連到「{displayTitle(d.linked)}」第 {d.linked.seq} 版。
          {!work.uncertain && (
            <>
              保存後，你可以維持原樣或再調整理解。
              <button
                onClick={() =>
                  set({ kind: "moment", content: d.content, name: d.name })
                }
              >
                改為單獨保存片刻
              </button>
            </>
          )}
        </p>
      )}
      {writing && picking && !work.uncertain ? (
        <>
          {selected}
          <h2>全部片刻</h2>
          <Directory
            rows={data.moments}
            paused={paused}
            filter={work.filter}
            change={(filter) => update({ ...work, filter })}
            open={open}
            full={d.sources.length >= 32}
            check={(m) =>
              d.sources.some((s) => sourceOf(d, s)?.source === m.id)
            }
            toggle={(m) => set(toggle(d, m))}
          />
        </>
      ) : (
        <>
          {writing && (
            <label>
              給這份理解一個名字（可留白）
              <input
                readOnly={work.uncertain}
                id="a-title"
                autoComplete="off"
                value={d.title}
                onChange={(e) => set({ ...d, title: e.target.value })}
              />
            </label>
          )}
          {!writing && import.meta.env.VITE_LIFE_OS_FULL === "1" && (
            <label>
              片刻名稱（可留白）
              <input
                readOnly={work.uncertain}
                id="moment-name"
                autoComplete="off"
                value={d.name ?? ""}
                onChange={(e) => set({ ...d, name: e.target.value })}
              />
            </label>
          )}
          <label htmlFor="a-body">{writing ? "我的理解" : "片刻內容"}</label>
          <textarea
            readOnly={work.uncertain}
            onFocus={(e) => e.target.scrollIntoView({ block: "center" })}
            onInput={(e) => {
              const input = e.currentTarget;
              const save = input.closest("fieldset")?.querySelector(".actions");
              if (
                save &&
                input.getBoundingClientRect().bottom >
                  save.getBoundingClientRect().top
              )
                input.scrollIntoView({ block: "center" });
            }}
            id="a-body"
            rows={8}
            autoComplete="off"
            spellCheck={false}
            value={body}
            placeholder={
              writing
                ? "可以先寫下還不確定的地方。"
                : "發生了什麼？幾個字也可以。"
            }
            onChange={(e) =>
              set(
                writing
                  ? { ...d, body: e.target.value }
                  : { ...d, content: e.target.value },
              )
            }
          />
          {!busy && !work.uncertain && (
            <small>還沒保存。關閉 App 後，可能需要重寫。</small>
          )}
          {writing && selected}
          {same && <small>內容和出處都沒有改變，可以直接返回。</small>}
          {body.trim() && !valid(d) && (
            <p role="alert">
              {writing && !d.sources.length
                ? "請先選擇出處。"
                : "請檢查內容長度與出處。正文最多 32,768 位元組，理解名稱最多 256 位元組。"}
            </p>
          )}
        </>
      )}
      {work.uncertain && (
        <>
          <p role="alert">這是已送出的草稿，僅供核對，無法再次提交。</p>
          {d.target && (
            <button
              className="link"
              onClick={() =>
                inspect({
                  page: d.kind,
                  id: d.target!.id,
                  revision: d.target!.revision,
                })
              }
            >
              查看修訂前的版本
            </button>
          )}
          {d.kind === "moment" && d.linked && (
            <button
              className="link"
              onClick={() =>
                inspect({
                  page: "understanding",
                  id: d.linked!.id,
                  revision: d.linked!.revision,
                })
              }
            >
              查看送出時連結的理解
            </button>
          )}
        </>
      )}
      {!!pending.length && !picking && (
        <p role="status">請先查看變動，再決定是否保留原出處。</p>
      )}
      {stale && (
        <p role="alert">
          原來的內容已改變，草稿未保存。請核對出處或回到最新版，保留你需要的文字。
        </p>
      )}
      <button className="link" onClick={discard}>
        {work.uncertain ? "× 移除這份核對副本" : "× 放棄這份草稿"}
      </button>
      {confirmation}
      <div className="actions">
        {picking && writing && !work.uncertain ? (
          <button
            className="primary"
            disabled={!d.sources.length || stale}
            onClick={() => {
              update({ ...work, picking: false });
              window.scrollTo(0, 0);
            }}
          >
            {modified ? "確認出處" : "用這些片刻寫理解"}
          </button>
        ) : (
          <button
            className="primary"
            disabled={
              !canWrite ||
              work.uncertain ||
              !valid(d) ||
              stale ||
              pending.length > 0 ||
              !!same
            }
            onClick={save}
          >
            {busy
              ? "保存中…"
              : modified
                ? "保存修訂"
                : writing
                  ? "留下這份理解"
                  : "留下這個片刻"}
          </button>
        )}
      </div>
    </fieldset>
  );
}
