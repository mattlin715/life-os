import React from "react";
import type { Moment, Understanding } from "./client";
import { clean, date, excerpt, matches, type Filter } from "./library";
import { displayTitle } from "./view";

type Item = Moment | Understanding;
export function Row({
  item,
  open,
  paused = false,
}: {
  item: Item;
  open: () => void;
  paused?: boolean;
}) {
  const thought = "body" in item;
  return (
    <button className={"row" + (paused ? " muted" : "")} onClick={open}>
      <span>
        {!thought&&item.name&&<strong>{item.name}</strong>}
        {thought && <strong>{displayTitle(item)}</strong>}
        {thought ? (
          item.title && <span>{excerpt(item.body)}</span>
        ) : (
          <span>{excerpt(item.content, 94)}</span>
        )}
        <small>
          {thought ? "建立 " : ""}
          {date(item.created_at)}
          {thought && item.seq > 1 && <> · 修訂 {date(item.saved_at)}</>}
        </small>
        {paused && <small>{thought ? "先放一放" : "回看時略過"}</small>}
      </span>
      <b aria-hidden>›</b>
    </button>
  );
}
type Props<T extends Item> = {
  rows: T[];
  thoughts?: boolean;
  paused: string[];
  filter: Filter;
  change: (f: Filter) => void;
  open: (row: T) => void;
  check?: (row: T) => boolean;
  toggle?: (row: T) => void;
  full?: boolean;
};
export function Directory<T extends Item>({
  rows,
  thoughts,
  paused,
  filter: f,
  change,
  open,
  check,
  toggle,
  full,
}: Props<T>) {
  const noun = thoughts ? "理解" : "片刻";
  const found = rows.filter((row) => matches(row, f, paused.includes(row.id)));
  const update = (patch: Partial<Filter>) =>
    change({ ...f, count: 10, ...patch });
  const summary = [
    f.query,
    f.from && "從 " + f.from,
    f.to && "到 " + f.to,
    f.visibility === "active"
      ? "一般"
      : f.visibility === "paused"
        ? "已暫放"
        : "",
  ]
    .filter(Boolean)
    .join(" · ");
  return (
    <>
      <button
        className="disclose"
        aria-expanded={f.expanded}
        onClick={() => change({ ...f, expanded: !f.expanded })}
      >
        找{noun} · {summary || "搜尋與日期"} {f.expanded ? "−" : "＋"}
      </button>
      {f.expanded && (
        <section className="filters">
          <label>
            關鍵字
            <input
              type="search"
              autoComplete="off"
              value={f.query}
              onChange={(e) => update({ query: e.target.value })}
            />
          </label>
          {thoughts && (
            <label>
              日期依據
              <select
                value={f.created ? "create" : "save"}
                onChange={(e) =>
                  update({ created: e.target.value === "create" })
                }
              >
                <option value="save">最近一次保存</option>
                <option value="create">建立日期</option>
              </select>
            </label>
          )}
          <div className="dates">
            {(["from", "to"] as const).map((k) => (
              <label key={k}>
                {k === "from" ? "開始日期" : "結束日期"}
                <input
                  type="date"
                  value={f[k]}
                  onChange={(e) => update({ [k]: e.target.value })}
                />
              </label>
            ))}
          </div>
          <label>
            顯示範圍
            <select
              value={f.visibility}
              onChange={(e) =>
                update({ visibility: e.target.value as Filter["visibility"] })
              }
            >
              <option value="all">全部</option>
              <option value="active">隱藏暫放項目</option>
              <option value="paused">只看暫放項目</option>
            </select>
          </label>
        </section>
      )}
      {summary && (
        <button
          className="link"
          onClick={() => change({ ...clean, expanded: f.expanded })}
        >
          清除查找條件
        </button>
      )}
      {f.to && f.from > f.to ? (
        <p role="alert">結束日期不能早於開始日期。</p>
      ) : !rows.length ? (
        <p>
          {thoughts
            ? "你寫下的理解會留在這裡，不用急著下結論。"
            : "還沒有片刻。從今天的一件小事開始吧。"}
        </p>
      ) : (
        <small role="status">
          {found.length
            ? "找到 " + found.length + " 筆"
            : "沒有符合條件的" + noun}
        </small>
      )}
      {found.slice(0, f.count).map((item) => (
        <div className="entry" key={item.id}>
          {check && (
            <label className="check">
              <input
                type="checkbox"
                checked={check(item)}
                disabled={full && !check(item)}
                aria-label={
                  "選取 " +
                  ("content" in item
                    ? excerpt(item.content)
                    : displayTitle(item))
                }
                onChange={() => toggle?.(item)}
              />
            </label>
          )}
          <Row
            item={item}
            open={() => open(item)}
            paused={paused.includes(item.id)}
          />
        </div>
      ))}
      {found.length > f.count && (
        <button
          className="wide"
          onClick={() => change({ ...f, count: f.count + 10 })}
        >
          顯示更多（還有 {found.length - f.count} 筆）
        </button>
      )}
    </>
  );
}
