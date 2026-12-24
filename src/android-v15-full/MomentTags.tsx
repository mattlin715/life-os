import React, { useEffect, useRef, useState } from "react";
import { facets, type Term, validTerms } from "./LocalTerms";
import type { LocalChange } from "./local";
import { call } from "./v15/records";

type Match = { ids: string[]; terms: Term[]; reasons: string[] };
type Props =
  | {
      mode: "edit";
      id: string;
      revision: string;
      save: (change: LocalChange) => void;
    }
  | { mode: "find"; current?: Match; apply: (match: Match | null) => void };
type Tags = { terms: Term[]; generation: number };
const key = (t: Term) =>
  JSON.stringify([t.facet, ...[t.term, t.counterpart].sort()]);
const name = (t: Term) =>
  t.counterpart ? t.term + " 與 " + t.counterpart : t.term;
const empty = { facet: "theme", term: "", counterpart: "" } as const;

export function MomentTags(props: Props) {
  const [data, setData] = useState<Tags | null>(null);
  const [options, list] = useState<Term[]>([]);
  const [chosen, select] = useState<Term[]>([]);
  const [draft, edit] = useState<Term>(empty);
  const [message, say] = useState("");
  const [busy, lock] = useState(false);
  const mounted = useRef(false);
  useEffect(() => {
    mounted.current = true;
    let active = true;
    const selection =
      props.mode === "edit"
        ? call<Tags>("filter_terms", { id: props.id, revision: props.revision })
        : Promise.resolve({ terms: props.current?.terms ?? [], generation: 0 });
    void Promise.all([selection, call<Term[]>("list_tags")])
      .then(([initial, all]) => {
        if (!active) return;
        setData(initial);
        select(initial.terms);
        list(all);
      })
      .catch(() => {
        if (active) say("無法讀取標籤，請重新開啟。");
      });
    return () => {
      mounted.current = false;
      active = false;
    };
  }, [props]);
  if (!data) return <p role="status">{message || "正在讀取標籤…"}</p>;
  const editing = props.mode === "edit";
  const keys = new Set(chosen.map(key));
  const pending = {
    ...draft,
    term: draft.term.trim(),
    counterpart: draft.counterpart.trim(),
  };
  const writing = !!(pending.term || pending.counterpart);
  const next = writing ? [...chosen, pending] : chosen;
  const valid = validTerms(next);
  const changed =
    next.length !== data.terms.length ||
    data.terms.some((t) => !keys.has(key(t)));
  const savedKeys = new Set(data.terms.map(key));
  const removing = editing && data.terms.some((t) => !keys.has(key(t)));
  const all = [
    ...new Map([...options, ...chosen].map((t) => [key(t), t])).values(),
  ];
  function toggle(tag: Term) {
    const next = keys.has(key(tag))
      ? chosen.filter((t) => key(t) !== key(tag))
      : [...chosen, tag];
    if (!validTerms(next)) {
      say("同一類最多選 8 個標籤。");
      return;
    }
    say("");
    select(next);
  }
  function add() {
    if (!writing || !valid) return;
    // A new label exists only on this moment. Until saved it belongs to
    // chosen, never the reusable list: removing it must leave no ghost chip.
    select(next);
    edit({ ...empty, facet: draft.facet });
    say("");
  }
  async function submit() {
    if (!data || busy || !valid) return;
    if (props.mode === "edit") {
      props.save({
        kind: "set_filter_terms",
        id: props.id,
        expected: props.revision,
        generation: data.generation,
        terms: next,
      });
      return;
    }
    if (!chosen.length) {
      props.apply(null);
      return;
    }
    lock(true);
    try {
      // The native API intersects conditions. Keep each exact facet/pair
      // intact and publish the union only after every lookup has succeeded.
      const revisions = new Set<string>();
      for (const tag of chosen) {
        const matches = await call<string[]>("match_terms", { terms: [tag] });
        if (!mounted.current) return;
        for (const id of matches) revisions.add(id);
      }
      props.apply({
        ids: [...revisions],
        terms: chosen,
        reasons: chosen.map((t) => facets[t.facet] + " · " + name(t)),
      });
    } catch {
      say("無法比對，請重新查看標籤。");
      lock(false);
    }
  }
  return (
    <section className="moment-tags">
      <h2>{editing ? "為這個片刻分類" : "按分類找片刻"}</h2>
      {editing ? (
        <form
          className="stack"
          onSubmit={(e) => {
            e.preventDefault();
            add();
          }}
        >
          <small>
            用主題、情緒、關係或價值衝突來標記，以後回看時就能按分類找回這個片刻。
          </small>
          <div className="tag-fields">
            <select
              aria-label="標籤類別"
              value={draft.facet}
              disabled={!!draft.counterpart}
              onChange={(e) =>
                edit({ ...draft, facet: e.target.value as Term["facet"] })
              }
            >
              {Object.entries(facets).map(([id, label]) => (
                <option value={id} key={id}>
                  {label}
                </option>
              ))}
            </select>
            <input
              type="text"
              autoComplete="off"
              aria-label="新增標籤"
              placeholder={
                draft.facet === "value_conflict" ? "一個在意的價值" : "新增標籤"
              }
              value={draft.term}
              onChange={(e) => edit({ ...draft, term: e.target.value })}
            />
            {draft.facet === "value_conflict" && (
              <input
                type="text"
                autoComplete="off"
                aria-label="另一個相衝的價值"
                placeholder="另一個相衝的價值"
                value={draft.counterpart}
                onChange={(e) =>
                  edit({ ...draft, counterpart: e.target.value })
                }
              />
            )}
            <button aria-label="加入標籤" disabled={!valid || !writing}>
              ＋
            </button>
          </div>
          {!valid && (
            <small role="alert">
              {keys.has(key(pending))
                ? "已選這個標籤。"
                : "每個標籤 1–40 字，每類最多 8 個。價值衝突需要兩個不同的值。"}
            </small>
          )}
        </form>
      ) : !all.length ? (
        <p>還沒有標籤。打開一個片刻，點標題旁的「為片刻分類」就可以新增。</p>
      ) : (
        <small>符合任一個所選標籤，就會列出這個片刻。</small>
      )}
      {Object.entries(facets).map(([id, label]) => {
        const tags = all.filter((t) => t.facet === id);
        return (
          tags.length > 0 && (
            <div key={id}>
              <h3>{label}</h3>
              <div className="tag-chips">
                {tags.map((t) => {
                  const selected = keys.has(key(t));
                  const erase = editing && selected;
                  const restore = editing && !selected && savedKeys.has(key(t));
                  const action = erase ? "刪除" : restore ? "復原" : "";
                  return (
                    <button
                      key={key(t)}
                      type="button"
                      className={restore ? "tag-restore" : undefined}
                      aria-pressed={selected}
                      aria-label={
                        action
                          ? action + label + "標籤「" + name(t) + "」"
                          : name(t)
                      }
                      disabled={busy}
                      onClick={() => toggle(t)}
                    >
                      {restore ? "復原 " : !editing && selected ? "✓ " : ""}
                      {name(t)}
                      {erase && (
                        <span className="tag-delete" aria-hidden="true">
                          {" "}
                          ×
                        </span>
                      )}
                    </button>
                  );
                })}
              </div>
            </div>
          )
        );
      })}
      {editing && removing ? (
        <small role="status">
          保存後只從這個片刻刪除。其他片刻仍在使用的標籤會留在清單中。
        </small>
      ) : editing && chosen.length > 0 ? (
        <small>點已選標籤上的 × 可以刪除。</small>
      ) : null}
      {busy && <p role="status">正在找片刻…</p>}
      {message && <p role="alert">{message}</p>}
      {(editing || !!all.length) && (
        <button
          className="primary"
          disabled={
            busy ||
            !valid ||
            (editing ? !changed : !chosen.length && !data.terms.length)
          }
          onClick={submit}
        >
          {editing
            ? next.length
              ? "保存標籤"
              : "確認刪除這個片刻的全部標籤"
            : chosen.length
              ? "查看片刻"
              : "清除標籤篩選"}
        </button>
      )}
    </section>
  );
}
