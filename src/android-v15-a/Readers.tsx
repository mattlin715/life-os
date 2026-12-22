import React, { useEffect, useState } from "react";
import { type AClient, type Moment, type Understanding } from "./client";
import { date, excerpt, type Library } from "./library";
import { Row } from "./Directory";
import { displayTitle } from "./view";

export type Detail = {
  page: "moment" | "understanding";
  id: string;
  revision?: string | null;
};
type Props = {
  store: AClient;
  data: Library;
  route: Detail;
  open: (d: Detail) => void;
};
function useRead<T>(read: () => Promise<T>, keys: React.DependencyList) {
  const [value, set] = useState<T>();
  const [error, fail] = useState(false);
  useEffect(() => {
    let live = true;
    read()
      .then((x) => {
        if (live) set(x);
      })
      .catch(() => {
        if (live) fail(true);
      });
    return () => {
      live = false;
    };
  }, keys);
  return {
    value,
    placeholder: (
      <p role="status">{error ? "這份內容目前無法讀取。" : "讀取中…"}</p>
    ),
  };
}
function Version({
  store,
  id,
  revision,
  open,
}: {
  store: AClient;
  id: string;
  revision: string;
  open: Props["open"];
}) {
  const { value: u, placeholder } = useRead(
    () => store.understanding(id, revision),
    [store, id, revision],
  );
  return u ? (
    <>
      <button
        className="row"
        onClick={() => open({ page: "understanding", id, revision })}
      >
        <span>
          <small>
            第 {u.seq} 版 · {date(u.saved_at)}
          </small>
          {displayTitle(u)}
        </span>
        <b aria-hidden>›</b>
      </button>
      {u.predecessor && (
        <Version {...{ store, id, open }} revision={u.predecessor} />
      )}
    </>
  ) : (
    placeholder
  );
}
function Citation({
  store,
  id,
  revision,
  open,
}: {
  store: AClient;
  id: string;
  revision: string;
  open: Props["open"];
}) {
  const { value: m, placeholder } = useRead(
    () => store.moment(id, revision),
    [store, id, revision],
  );
  return m ? (
    <div className="citation">
      {import.meta.env.VITE_LIFE_OS_FULL === "1" && (
        <small>
          本人記錄 ·{" "}
          {m.current_revision === revision
            ? "目前版本"
            : m.current_revision
              ? "已更正，顯示當時版本"
              : "當時版本"}
        </small>
      )}
      <details>
        <summary>
          {date(m.created_at)}
          <br />
          {m.name ?? excerpt(m.content, 36)}
        </summary>
        <p className="prose">{m.content}</p>
      </details>
      <button
        className="link"
        aria-label="查看當時版本"
        onClick={() => open({ page: "moment", id, revision })}
      >
        →
      </button>
    </div>
  ) : (
    placeholder
  );
}
export function ThoughtReader({
  store,
  data,
  route,
  open,
  actions,
}: { actions: (u: Understanding) => React.ReactNode } & Props) {
  const { id, revision } = route;
  const latest = data.thoughts.find((t) => t.id === id);
  const [sources, showSources] = useState(false),
    [history, showHistory] = useState(false);
  const { value: u, placeholder } = useRead(
    async () => (revision ? store.understanding(id, revision) : latest),
    [store, id, revision],
  );
  if (!latest) return <p>這份理解已不在目錄。</p>;
  if (!u) return placeholder;
  const later = data.moments.filter((m) =>
    m.links?.some(
      (l) => l.understanding === id && (!revision || l.revision === revision),
    ),
  );
  return (
    <>
      <small>
        {revision ? "當時的理解" : "我目前的理解"} · 第 {u.seq} 版
      </small>
      {u.author === "assisted" && <small>本人修改 AI 起草內容</small>}
      {u.author === "adopted_ai" && <small>採用 AI 起草原文</small>}
      {u.title && <h1>{u.title}</h1>}
      <p className="a-prose prose lead">{u.body}</p>
      {u.references?.map((item, i) =>
        item.state === "removed" ? (
          <p key={i}>當時的 AI 參考已失效或移除。</p>
        ) : (
          <details key={item.revision}>
            <summary>這一版保留的 AI 參考</summary>
            <small>
              {item.provider} · {item.model} ·{" "}
              {new Date(item.at * 1000).toLocaleString("zh-TW")}
            </small>
            <p className="a-prose">{item.reference.text}</p>
            {item.reference.interpretation && (
              <p>暫時的解釋 · {item.reference.interpretation}</p>
            )}
            <p>仍然未知 · {item.reference.uncertainty}</p>
            {item.reference.citations.map((c, n) => (
              <blockquote key={n}>
                {c.field === "moment"
                  ? "片刻"
                  : c.field === "supplement"
                    ? "補充"
                    : "本人回答"}
                「{c.quote}」
              </blockquote>
            ))}
          </details>
        ),
      )}
      <small>
        由你撰寫 · {u.seq === 1 ? "建立" : "修訂"} {date(u.saved_at)}
      </small>
      {revision && (
        <button
          className="wide"
          onClick={() => open({ page: "understanding", id })}
        >
          查看目前版本，才能編輯
        </button>
      )}
      <details
        className="fold"
        onToggle={(e) => showSources(e.currentTarget.open)}
      >
        <summary>
          這份理解是怎麼來的？<small>{u.refs.length} 筆出處</small>
        </summary>
        {sources &&
          u.refs.map((r) => (
            <div className="source" key={r.ordinal}>
              <small>
                {r.ordinal} · {r.role === "start" ? "起點" : "出處"}
              </small>
              {r.state === "bound" && r.source && r.revision ? (
                <Citation
                  store={store}
                  id={r.source}
                  revision={r.revision}
                  open={open}
                />
              ) : (
                <p>這個片刻已移除</p>
              )}
            </div>
          ))}
      </details>
      {!!later.length && (
        <details className="fold">
          <summary>後來發生的事（{later.length}）</summary>
          <small>這些片刻連到理解。只有另外選取，才會成為出處。</small>
          {later.map((m) => (
            <Row
              key={m.id}
              item={m}
              open={() => open({ page: "moment", id: m.id })}
            />
          ))}
        </details>
      )}
      {u.predecessor && !revision && (
        <details
          className="fold"
          onToggle={(e) => showHistory(e.currentTarget.open)}
        >
          <summary>我以前是怎麼想的？</summary>
          {history && (
            <Version
              store={store}
              id={id}
              revision={u.predecessor}
              open={open}
            />
          )}
        </details>
      )}
      {!revision && actions(u)}
    </>
  );
}
export function MomentReader({
  store,
  route,
  data,
  open,
  actions,
}: {
  actions: (m: Moment, linked?: Understanding) => React.ReactNode;
} & Props) {
  const { id, revision } = route;
  const { value, placeholder } = useRead(
    async () => ({
      m: await store.moment(id, revision),
      ids: await store.byMoment(id),
    }),
    [store, id, revision],
  );
  if (!data.moments.some((m) => m.id === id))
    return <p>這個片刻已不在目錄。</p>;
  if (!value) return placeholder;
  const { m, ids } = value;
  const linked = data.thoughts.find((t) =>
    m.links?.some((l) => l.understanding === t.id),
  );
  return (
    <>
      <small>{date(m.created_at)}</small>
      <h1>{revision ? "當時引用的片刻" : "記下的片刻"}</h1>
      {m.name && <h1>{m.name}</h1>}
      <p className="a-prose prose lead">{m.content}</p>
      {revision ? (
        <>
          <small>
            {m.current_revision === m.revision
              ? "與目前內容相同"
              : "目前內容已有更正"}
          </small>
          <button className="wide" onClick={() => open({ page: "moment", id })}>
            查看目前片刻
          </button>
        </>
      ) : (
        actions(m, linked)
      )}
      {!!ids.length && (
        <section>
          <h2>相關理解</h2>
          {data.thoughts
            .filter((u) => ids.includes(u.id))
            .map((u) => (
              <Row
                key={u.id}
                item={u}
                open={() => open({ page: "understanding", id: u.id })}
              />
            ))}
        </section>
      )}
      {m.links?.map((l) => (
        <button
          className="link"
          key={l.revision}
          onClick={() =>
            open({
              page: "understanding",
              id: l.understanding,
              revision: l.revision,
            })
          }
        >
          回到新增片刻時的理解版本 →
        </button>
      ))}
    </>
  );
}
