import { day, type Library } from "../android-v15-a/library";
import type { Moment, Understanding } from "../android-v15-a/client";

export type Item = Moment | Understanding;
export type Identity = {
  kind: "moment" | "view";
  id: string;
  revision: string;
};
export type Filter = {
  from: string;
  to: string;
  topic: string;
  emotion: string;
  relationship: string;
  firstValue: string;
  secondValue: string;
  includePaused: boolean;
};
export const emptyFilter: Filter = {
  from: "",
  to: "",
  topic: "",
  emotion: "",
  relationship: "",
  firstValue: "",
  secondValue: "",
  includePaused: false,
};
export const identity = (r: Item): Identity => ({
  kind: "body" in r ? "view" : "moment",
  id: r.id,
  revision: r.revision,
});
export const key = (r: Identity) => JSON.stringify([r.kind, r.id, r.revision]);
export const exact = (lib: Library, ref: Identity): Item | undefined =>
  (ref.kind === "view" ? lib.thoughts : lib.moments).find(
    (r) => r.id === ref.id && r.revision === ref.revision,
  );
export const content = (r: Item) => ("body" in r ? r.body : r.content);
const normalize = (s: string) => s.normalize("NFKC").toLowerCase().trim();
export function validate(f: Filter) {
  if (
    [f.from, f.to].some(
      (s) => s && (!/^\d{4}-\d\d-\d\d$/.test(s) || day(s + "T12:00:00") !== s),
    ) ||
    (f.from && f.to && f.to < f.from)
  )
    return "請確認日期範圍。";
  if (
    Boolean(f.firstValue.trim()) !== Boolean(f.secondValue.trim()) ||
    (f.firstValue.trim() &&
      normalize(f.firstValue) === normalize(f.secondValue))
  )
    return "請輸入兩個不同的在意之處。";
  return "";
}
// Explicit local signals only. Every match is explainable from visible words.
// A relationship or emotion is never inferred or saved as a property of a person.
export function find(rows: Item[], f: Filter, paused: string[], limit = 10) {
  if (validate(f) || !Number.isInteger(limit) || limit < 1 || limit > 100)
    throw new Error("invalid_filter");
  const terms = [
    ["關鍵字", f.topic],
    ["感受", f.emotion],
    ["關係", f.relationship],
    ["在意", f.firstValue],
    ["另一個在意", f.secondValue],
  ].filter(([, s]) => s.trim());
  const found: { item: Item; reasons: string[] }[] = [];
  for (const item of rows) {
    if (!f.includePaused && paused.includes(item.id)) continue;
    const when = item.created_at;
    const local = when && Number.isFinite(Date.parse(when)) ? day(when) : null;
    if (
      (f.from || f.to) &&
      (!local || local < f.from || (f.to && local > f.to))
    )
      continue;
    const fields = [
      content(item),
      ("body" in item ? item.title : item.name) ?? "",
    ].map(normalize);
    if (!terms.every(([, s]) => fields.some((v) => v.includes(normalize(s)))))
      continue;
    const reasons = terms.map(([k, s]) => k + " · " + s.trim());
    if (local && (f.from || f.to)) reasons.push("記錄日 · " + local);
    found.push({ item, reasons });
    if (found.length > limit) break;
  }
  return { rows: found.slice(0, limit), more: found.length > limit };
}

// Each origin owns only its own additions. Manual picks and overlapping groups survive withdrawal.
export type Pick = { ref: Identity; owners: string[] };
export function select(
  prev: Pick[],
  refs: Identity[],
  owner: string,
  on: boolean,
): Pick[] {
  const map = new Map(prev.map((p) => [key(p.ref), p]));
  for (const ref of refs) {
    const k = key(ref),
      old = map.get(k)?.owners ?? [];
    const owners = on
      ? Array.from(new Set([...old, owner]))
      : owner === "manual"
        ? []
        : old.filter((x) => x !== owner);
    if (owners.length) map.set(k, { ref: { ...ref }, owners });
    else map.delete(k);
  }
  if (map.size > 32) throw new Error("limit");
  return Array.from(map.values());
}

export type DirectView = { parent: Identity; child: Identity };
export function related(
  root: Understanding,
  data: Library,
  paused: string[],
  edges: DirectView[],
) {
  const head = identity(root);
  if (paused.includes(root.id) || !exact(data, head)) return [];
  const refs: Identity[] = [];
  for (const r of root.refs) {
    if (r.state === "bound" && r.source && r.revision)
      refs.push({ kind: "moment", id: r.source, revision: r.revision });
  }
  for (const edge of edges)
    if (
      key(edge.parent) === key(head) &&
      edge.child.kind === "view" &&
      edge.child.id !== root.id
    )
      refs.push(edge.child);
  return [
    ...new Map(
      refs
        .filter((r) => !paused.includes(r.id) && exact(data, r))
        .map((r) => [key(r), r]),
    ).values(),
  ];
}

export function compare(data: Library, picks: Pick[]) {
  return picks.map((p) => {
    const row = exact(data, p.ref);
    if (!row) throw new Error("stale_selection");
    return row;
  });
}

// Count local calendar days, not UTC hours (DST). Clamp to the last day
// of a shorter month. Only explicit review starts consume an invitation.
export function due(
  frequency: "week" | "twoWeeks" | "month" | "off",
  last: Date | null,
  now = new Date(),
) {
  if (frequency === "off") return false;
  if (!last) return true;
  const next = new Date(last);
  if (frequency === "month") {
    next.setMonth(next.getMonth() + 2, 0);
    next.setDate(Math.min(last.getDate(), next.getDate()));
  } else next.setDate(last.getDate() + (frequency === "week" ? 7 : 14));
  return day(now) >= day(next);
}

// Remove a paused or deselected parent without withdrawing independent picks.
export function withdraw(picks: Pick[], refs: Identity[]) {
  const owners = new Set(refs.map(key));
  return picks.flatMap((p) => {
    if (owners.has(key(p.ref))) return [];
    const keep = p.owners.filter((owner) => !owners.has(owner));
    return keep.length ? [{ ref: p.ref, owners: keep }] : [];
  });
}
