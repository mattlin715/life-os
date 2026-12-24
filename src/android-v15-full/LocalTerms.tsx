import React, { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { LocalChange } from "./local";
export const facets = {
  theme: "主題",
  emotion: "情緒",
  relationship: "關係",
  value_conflict: "價值衝突",
};
export type Term = {
  facet: keyof typeof facets;
  term: string;
  counterpart: string;
};
const call = <T,>(op: string, fields: object) =>
  invoke<T>("v15_core", { request: { op, ...fields } });
const text = (t: Term) =>
  facets[t.facet] +
  " · " +
  t.term +
  (t.counterpart ? " 與 " + t.counterpart : "");
function Fields({
  terms,
  change,
}: {
  terms: Term[];
  change: (terms: Term[]) => void;
}) {
  const replace = (i: number, t: Term) =>
    change(terms.map((v, j) => (i === j ? t : v)));
  return (
    <>
      {terms.map((t, i) => (
        <div className="panel" key={i}>
          <label>
            類別
            <select
              value={t.facet}
              onChange={(e) =>
                replace(i, {
                  facet: e.target.value as Term["facet"],
                  term: "",
                  counterpart: "",
                })
              }
            >
              {Object.entries(facets).map(([key, title]) => (
                <option key={key} value={key}>
                  {title}
                </option>
              ))}
            </select>
          </label>
          <label>
            {t.facet === "value_conflict" ? "一個在意的價值" : facets[t.facet]}
            <input
              autoComplete="off"
              value={t.term}
              onChange={(e) => replace(i, { ...t, term: e.target.value })}
            />
          </label>
          {t.facet === "value_conflict" && (
            <label>
              另一個相衝的價值
              <input
                autoComplete="off"
                value={t.counterpart}
                onChange={(e) =>
                  replace(i, { ...t, counterpart: e.target.value })
                }
              />
            </label>
          )}
          <button
            className="link"
            onClick={() => change(terms.filter((_, j) => j !== i))}
          >
            移除第 {i + 1} 項
          </button>
        </div>
      ))}
      {terms.length < 32 && (
        <button
          onClick={() =>
            change([...terms, { facet: "theme", term: "", counterpart: "" }])
          }
        >
          新增一項條件
        </button>
      )}
    </>
  );
}
export function validTerms(terms: Term[]) {
  const seen = new Set<string>();
  for (const t of terms) {
    const pair = t.facet === "value_conflict";
    const values = pair ? [t.term, t.counterpart].sort() : [t.term];
    const key = JSON.stringify([t.facet, ...values]);
    if (
      seen.has(key) ||
      terms.filter((v) => v.facet === t.facet).length > 8 ||
      values.some((v) => !v || v !== v.trim() || [...v].length > 40) ||
      (pair ? t.term === t.counterpart : !!t.counterpart)
    )
      return false;
    seen.add(key);
  }
  return true;
}
type Terms = { generation: number; terms: Term[] };
export function TermEditor({
  id,
  revision,
  enabled,
  save,
}: {
  id: string;
  revision: string;
  enabled: boolean;
  save: (change: LocalChange, done: () => void) => void;
}) {
  const [data, set] = useState<Terms | null>(null),
    [message, say] = useState(""),
    [loading, load] = useState(false);
  return (
    <section className="panel">
      {!data ? (
        <button
          disabled={!enabled || loading}
          onClick={async () => {
            load(true);
            say("");
            try {
              set(await call<Terms>("filter_terms", { id, revision }));
            } catch {
              say("片刻可能已有新版，請重新開啟。");
            } finally {
              load(false);
            }
          }}
        >
          我的查找條件（選填）
        </button>
      ) : (
        <fieldset disabled={!enabled}>
          <legend>這一版片刻的查找條件</legend>
          <p>
            只在這部裝置查找，完整匯出會包含這些詞。更正或刪除片刻會清除條件。不傳給
            AI。
          </p>
          <Fields
            terms={data.terms}
            change={(terms) => set({ ...data, terms })}
          />
          <small>
            每類至多 8 項，每個詞 1–40
            字。不同的值可以並存。價值衝突需填兩個不同的詞，順序相反視為同一組。
          </small>
          {!validTerms(data.terms) && (
            <p role="alert">請檢查空白、長度、重複或超過上限的項目。</p>
          )}
          <button
            className="primary"
            disabled={
              !validTerms(data.terms) ||
              (!data.terms.length && !data.generation)
            }
            onClick={() =>
              save(
                { kind: "set_filter_terms", id, expected: revision, ...data },
                () => {
                  set(null);
                  say("已更新這一版的查找條件。");
                },
              )
            }
          >
            {data.terms.length ? "保存這些查找條件" : "確認清空查找條件"}
          </button>
          <button onClick={() => set(null)}>取消編輯條件</button>
        </fieldset>
      )}
      {message && <p role="status">{message}</p>}
    </section>
  );
}
export function TermSearch({
  apply,
}: {
  apply: (value: { ids: string[]; reasons: string[] } | null) => void;
}) {
  const [terms, set] = useState<Term[]>([]),
    [error, say] = useState(""),
    [busy, wait] = useState(false);
  return (
    <details className="fold">
      <summary>按我填過的條件找片刻</summary>
      <p>
        只找這一版有填寫、每一項都完全相符的片刻。可同時使用日期範圍。未填不代表沒有這種感受。
      </p>
      <fieldset disabled={busy}>
        <Fields
          terms={terms}
          change={(v) => {
            set(v);
            apply(null);
            say("");
          }}
        />
        <button
          disabled={!terms.length || !validTerms(terms)}
          onClick={async () => {
            wait(true);
            try {
              const ids = await call<string[]>("match_terms", { terms });
              apply({ ids, reasons: terms.map(text) });
            } catch {
              say("無法核對條件，請重新查看。");
            } finally {
              wait(false);
            }
          }}
        >
          比對已填條件
        </button>
        <button
          onClick={() => {
            apply(null);
            set([]);
            say("");
          }}
        >
          清除已填條件篩選
        </button>
      </fieldset>
      {error && <p role="alert">{error}</p>}
    </details>
  );
}
