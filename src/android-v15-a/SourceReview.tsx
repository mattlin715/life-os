import React, { useEffect, useState } from "react";
import type { AClient } from "./client";
import type { Change } from "./sourceChanges";

export function SourceReview({
  change,
  store,
  accept,
}: {
  change: Change;
  store: AClient;
  accept: () => void;
}) {
  const { ref, latest } = change;
  const [then, setThen] = useState<string>();
  const [failed, fail] = useState(false);
  const { source, revision, state } = ref;
  useEffect(() => {
    if (state === "removed" || !latest || !source || !revision) return;
    let live = true;
    store
      .moment(source, revision)
      .then((m) => {
        if (
          m.id !== source ||
          m.revision !== revision ||
          (m.current_revision && m.current_revision !== latest.revision)
        )
          throw new Error("changed");
        if (live) setThen(m.content);
      })
      .catch(() => {
        if (live) fail(true);
      });
    return () => {
      live = false;
    };
  }, [store, source, revision, state, latest?.revision]);
  return (
    <section className="panel" role="alert">
      <h2>第 {ref.ordinal} 筆出處有變動</h2>
      {state === "removed" ? (
        <>
          <p>原片刻已移除，只能保留移除標記。你寫的理解仍在。</p>
          <button onClick={accept}>已查看變動，保留移除標記</button>
        </>
      ) : failed || !latest || !source || !revision ? (
        <p>暫時無法核對版本。請先離開草稿，再回來查看。</p>
      ) : then === undefined ? (
        <p>正在讀取當時出處…</p>
      ) : (
        <>
          <small>當時引用的片刻</small>
          <p className="prose">{then}</p>
          <small>目前的片刻</small>
          <p className="prose">{latest.content}</p>
          <p>要引用新版，請移除這筆選取，再自行加入目前的片刻。</p>
          <button onClick={accept}>已查看變動，保留當時出處</button>
        </>
      )}
    </section>
  );
}
