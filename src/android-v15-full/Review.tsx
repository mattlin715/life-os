import { TermSearch } from "./LocalTerms";
import React, { useState } from "react";
import type { Library } from "../android-v15-a/library";
import { date, excerpt } from "../android-v15-a/library";
import type { Understanding } from "../android-v15-a/client";
import { displayTitle } from "../android-v15-a/view";
import {
  find,
  withdraw,
  select,
  exact,
  identity,
  content,
  related,
  key,
  emptyFilter,
  validate,
  type Filter,
  type Pick,
  type Identity,
  type Item,
  type DirectView,
} from "./selection";

export type Session = {
  picks: Pick[];
  filter: Filter;
  limits: [number, number];
  reading: boolean;
};
export function startSelection(root?: Item): Session {
  return {
    picks: root ? [{ ref: identity(root), owners: ["manual"] }] : [],
    filter: emptyFilter,
    limits: [10, 10],
    reading: false,
  };
}
const title = (r: Item) =>
  "body" in r ? displayTitle(r) : (r.name ?? excerpt(r.content, 42));
const heading = (r: Item) =>
  "body" in r ? "我的理解 · 第 " + r.seq + " 版" : "片刻";
const labels = {
  topic: "主題或關鍵字",
  emotion: "感受",
  relationship: "關係或稱呼",
  firstValue: "在意的事",
  secondValue: "同時在意的另一件事",
  from: "從哪一天",
  to: "到哪一天",
};
export function Review({
  canWrite,
  data,
  paused,
  session: s,
  update,
  open,
  close,
  edges = [],
  write,
}: {
  canWrite: boolean;
  data: Library;
  paused: string[];
  session: Session;
  update: (s: Session) => void;
  open: (row: Item) => void;
  close: () => void;
  edges?: DirectView[];
  write: (moments: Identity[], target?: Understanding) => void;
}) {
  const [input, set] = useState(s.filter);
  const [matching, match] = useState<{
    ids: string[];
    reasons: string[];
  } | null>(null);
  const [problem, warn] = useState("");
  const [target, choose] = useState("");
  const chosen = new Map(s.picks.map((p) => [key(p.ref), p]));
  const items = s.picks.map(({ ref }) => exact(data, ref));
  const views = items.filter((v): v is Understanding => !!v && "body" in v);
  const moments = s.picks.map((p) => p.ref).filter((x) => x.kind === "moment");
  const stale = items.includes(undefined);
  function change(refs: Identity[], owner: string, on: boolean) {
    try {
      const picks =
        !on && owner === "manual"
          ? withdraw(s.picks, refs)
          : select(s.picks, refs, owner, on);
      update({ ...s, picks, reading: false });
      warn("");
      choose("");
    } catch {
      warn("這次最多選取 32 筆，剛才的選擇沒有改變。");
    }
  }
  const filterError = validate(input);
  function directory(rows: Item[], i: 0 | 1) {
    const page = find(
      matching ? rows.filter((r) => matching.ids.includes(r.revision)) : rows,
      s.filter,
      paused,
      s.limits[i],
    );
    const count = s.picks.filter(
      (p) => p.ref.kind === (i ? "view" : "moment"),
    ).length;
    return (
      <details className="fold" open={i === 0}>
        <summary>
          {i ? "我的理解 · 目前的看法" : "片刻 · 記下的經驗"}（已選 {count}）
        </summary>
        {!page.rows.length && <p>目前沒有符合的內容。</p>}
        {page.rows.map(({ item, reasons }) => {
          const ref = identity(item),
            k = key(ref);
          return (
            <div
              key={k}
              className={"chosen" + (paused.includes(item.id) ? " muted" : "")}
            >
              <label className="check">
                <input
                  type="checkbox"
                  checked={chosen.has(k)}
                  onChange={(e) => change([ref], "manual", e.target.checked)}
                />
                {title(item)}
              </label>
              <small>
                {date(item.created_at)}
                {paused.includes(item.id) ? " · 這次單獨加入" : ""}
              </small>
              {reasons.length > 0 && (
                <small>找到「{reasons.join("、")}」</small>
              )}
              <button className="link" onClick={() => open(item)}>
                {i ? "讀這份理解" : "讀這個片刻"} ›
              </button>
            </div>
          );
        })}
        {page.more && s.limits[i] < 100 && (
          <button
            onClick={() => {
              const limits: [number, number] = [...s.limits];
              limits[i] += 10;
              update({ ...s, limits });
            }}
          >
            顯示更多
          </button>
        )}
        {page.more && s.limits[i] === 100 && (
          <p>已列出前 100 筆，請縮小查找範圍。</p>
        )}
      </details>
    );
  }
  return (
    <>
      <small>回看 · 只在這部裝置</small>
      <h1>{s.reading ? "一起讀，慢慢看" : "這次想一起看什麼？"}</h1>
      <p>片刻是記下的經驗，理解是你現在的看法。勾選不會傳送資料。</p>
      {problem && <p role="alert">{problem}</p>}
      {stale && (
        <p role="alert">有內容已更正或移除。請取消該筆，再查看目前版本。</p>
      )}
      {!!s.picks.length && (
        <section className="panel">
          <h2>這次的選擇 · {s.picks.length}／32</h2>
          {s.picks.map(({ ref }, i) => {
            const item = items[i];
            return (
              <div className="chosen" key={key(ref)}>
                <small>
                  {item ? heading(item) : "無法沿用"}
                  {ref === moments[0] ? " · 起點" : ""}
                </small>
                {item && (
                  <details open={s.reading}>
                    <summary>{title(item)}</summary>
                    <p className="prose">{content(item)}</p>
                  </details>
                )}
                {!s.reading && (
                  <button
                    className="link"
                    onClick={() => change([ref], "manual", false)}
                  >
                    取消第 {i + 1} 筆
                  </button>
                )}
              </div>
            );
          })}
        </section>
      )}
      {!s.reading ? (
        <>
          {views
            .filter((view) =>
              chosen.get(key(identity(view)))?.owners.includes("manual"),
            )
            .map((view) => {
              const group = related(view, data, paused, edges);
              if (!group.length) return null;
              const owner = key(identity(view));
              const active = group.some((ref) =>
                chosen.get(key(ref))?.owners.includes(owner),
              );
              return (
                <section className="panel" key={owner}>
                  <h2>「{displayTitle(view)}」最近一次的出處</h2>
                  <small>只列出可以沿用的直接關聯，不會帶入更早的來源。</small>
                  {group.map((ref) => (
                    <p key={key(ref)}>{title(exact(data, ref)!)}</p>
                  ))}
                  <button onClick={() => change(group, owner, !active)}>
                    {active ? "取消這組選取" : "加入這 " + group.length + " 筆"}
                  </button>
                </section>
              );
            })}
          <details className="fold">
            <summary>找片刻與理解 · 搜尋與日期</summary>
            <p>
              只比對你填的詞。兩件在意的事須同時出現，系統不判定它們是否衝突。
            </p>
            {(Object.keys(labels) as (keyof typeof labels)[]).map((k) => (
              <label key={k}>
                {labels[k]}
                <input
                  type={k === "from" || k === "to" ? "date" : "search"}
                  autoComplete="off"
                  maxLength={60}
                  value={input[k]}
                  onChange={(e) => set({ ...input, [k]: e.target.value })}
                />
              </label>
            ))}
            <label className="check">
              <input
                type="checkbox"
                checked={input.includePaused}
                onChange={(e) =>
                  set({ ...input, includePaused: e.target.checked })
                }
              />
              顯示先略過與先放一放的內容
            </label>
            {filterError && <p role="alert">{filterError}</p>}
            <button
              disabled={!!filterError}
              onClick={() => update({ ...s, filter: input, limits: [10, 10] })}
            >
              套用查找條件
            </button>
            <button
              className="link"
              onClick={() => {
                set(emptyFilter);
                update({ ...s, filter: emptyFilter, limits: [10, 10] });
              }}
            >
              清除查找條件
            </button>
          </details>
          <TermSearch apply={match} />
          {matching && (
            <p role="status">
              只列出符合全部條件的片刻 · {matching.reasons.join("、")}
              。已選內容維持原樣。
            </p>
          )}
          {directory(data.moments, 0)}
          {!matching && directory(data.thoughts, 1)}
          <button
            className="primary"
            disabled={stale || !s.picks.length}
            onClick={() => {
              update({ ...s, reading: true });
              window.scrollTo(0, 0);
            }}
          >
            一起閱讀已選內容
          </button>
        </>
      ) : (
        <>
          <p>理解留在這次並讀畫面，沒有自動成為新片刻或出處。</p>
          <label>
            這次想怎麼留下？
            <select value={target} onChange={(e) => choose(e.target.value)}>
              <option value="">留下一份新的理解</option>
              {views.map((v) => (
                <option key={v.id} value={key(identity(v))}>
                  更新：{displayTitle(v)}
                </option>
              ))}
            </select>
          </label>
          <p>
            {target
              ? "會保留原出處，請再核對本次加入的片刻。"
              : "新理解需要至少一個片刻。可以只讀，不必留下結論。"}
          </p>
          <button
            className="primary"
            disabled={
              !canWrite ||
              stale ||
              (target
                ? !views.some((v) => key(identity(v)) === target)
                : !moments.length)
            }
            onClick={() =>
              write(
                moments,
                views.find((v) => key(identity(v)) === target),
              )
            }
          >
            自己寫下理解
          </button>
          <button
            className="link"
            onClick={() => update({ ...s, reading: false })}
          >
            調整這次選擇
          </button>
        </>
      )}
      {!!s.picks.length && (
        <button
          className="link"
          onClick={() => {
            choose("");
            warn("");
            update({ ...s, picks: [], reading: false });
          }}
        >
          清除這次選擇
        </button>
      )}
      <button className="link" onClick={close}>
        先到這裡
      </button>
    </>
  );
}
