import type { AClient, Moment, Understanding, SourceChoice } from "./client";
import type { Draft } from "./draft";
import { displayTitle } from "./view";

export type Library = { moments: Moment[]; thoughts: Understanding[] };
export type Filter = {
  query: string;
  from: string;
  to: string;
  created: boolean;
  visibility: "all" | "active" | "paused";
  count: number;
  expanded: boolean;
};
export const clean: Filter = {
  query: "",
  from: "",
  to: "",
  created: false,
  visibility: "all",
  count: 10,
  expanded: false,
};
export const day = (time: string | Date) => {
  const d = new Date(time);
  return [
    d.getFullYear(),
    String(d.getMonth() + 1).padStart(2, "0"),
    String(d.getDate()).padStart(2, "0"),
  ].join("-");
};
export function recent(days: number, now = new Date()) {
  const start = new Date(now);
  start.setDate(start.getDate() - days + 1);
  return {
    ...clean,
    from: day(start),
    to: day(now),
    visibility: "active" as const,
  };
}
export function date(time?: string) {
  if (!time) return "";
  const d = new Date(time);
  return day(d).split("-").join("/") + " · " + d.toTimeString().slice(0, 5);
}
export const excerpt = (s: string, n = 64) => {
  const chars = Array.from(s.trim().replace(/\s+/gu, " "));
  return chars.slice(0, n).join("") + (chars.length > n ? "…" : "");
};
const normalized = (s: string) => s.normalize("NFKC").toLowerCase();
export function matches(
  row: Moment | Understanding,
  f: Filter,
  paused: boolean,
) {
  if (f.visibility !== "all" && paused !== (f.visibility === "paused"))
    return false;
  const when = "body" in row && !f.created ? row.saved_at : row.created_at;
  if (
    (f.from || f.to) &&
    (!when || day(when) < f.from || (f.to && day(when) > f.to))
  )
    return false;
  const term = normalized(f.query.trim());
  return (
    !term ||
    ("body" in row ? [displayTitle(row), row.body] : [row.name??"", row.content]).some((s) =>
      normalized(s).includes(term),
    )
  );
}

// Native cursors delimit transport, never the search domain. Only active heads live in this projection.
export async function library(store: AClient): Promise<Library> {
  const moments: Moment[] = [],
    thoughts: Understanding[] = [];
  let cursor: string | null = null;
  do {
    const page = await store.moments(cursor);
    moments.push(...page.items);
    cursor = page.cursor;
  } while (cursor);
  do {
    const page = await store.understandings(cursor);
    for (const id of page.ids) thoughts.push(await store.understanding(id));
    cursor = page.cursor;
  } while (cursor);
  return { moments, thoughts };
}
export type Writing = Extract<Draft, { kind: "understanding" }>;
export function sourceOf(d: Writing, s: SourceChoice) {
  return s.action === "add"
    ? s
    : d.target?.refs.find((r) => r.ordinal === s.ordinal);
}
export function toggle(d: Writing, m: Moment): Writing {
  const index = d.sources.findIndex((s) => sourceOf(d, s)?.source === m.id);
  if (index >= 0) return remove(d, index);
  if (d.sources.length >= 32) return d;
  return {
    ...d,
    sources: [
      ...d.sources,
      {
        action: "add",
        source: m.id,
        revision: m.revision,
        role: d.target || d.sources.length ? "later" : "start",
      },
    ],
  };
}
export function remove(d: Writing, i: number): Writing {
  const sources = d.sources.filter((_, j) => i !== j);
  if (
    !d.target &&
    sources.length &&
    !sources.some((s) => s.action === "add" && s.role === "start")
  ) {
    const first = sources[0];
    if (first.action === "add") sources[0] = { ...first, role: "start" };
  }
  return { ...d, sources };
}
export function unchanged(d: Draft) {
  if (d.kind === "moment") return d.target?.content === d.content && (d.name??"").trim()===(d.target?.name??"");
  return (
    d.target &&
    d.target.body === d.body &&
    d.title.trim() === (d.target.title ?? "") &&
    d.sources.length === d.target.refs.length &&
    d.sources.every(
      (s, i) => s.action === "keep" && s.ordinal === d.target?.refs[i].ordinal,
    )
  );
}
export function current(d: Draft, data: Library) {
  if (d.kind === "moment")
    return (
      (!d.target ||
        data.moments.some(
          (m) => m.revision === d.target?.revision && m.id === d.target.id,
        )) &&
      (!d.linked ||
        data.thoughts.some(
          (u) => u.id === d.linked?.id && u.revision === d.linked.revision,
        ))
    );
  return (
    (!d.target ||
      data.thoughts.some(
        (u) => u.id === d.target?.id && u.revision === d.target.revision,
      )) &&
    d.sources.every(
      (s) =>
        s.action === "keep" ||
        data.moments.some(
          (m) => m.id === s.source && m.revision === s.revision,
        ),
    )
  );
}
