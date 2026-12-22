import type { Moment, Request, SourceChoice, Understanding } from "./client";
export type Draft =
  | {
      kind: "moment";
      content: string;
      name?: string;
      target?: Moment;
      linked?: Understanding;
    }
  | {
      kind: "understanding";
      title: string;
      body: string;
      sources: SourceChoice[];
      target?: Understanding;
    };
const bytes = (s: string) => new TextEncoder().encode(s).length;
export function request(d: Draft): Request {
  if (d.kind === "moment")
    return d.target
      ? {
          kind: "moment_correct",
          id: d.target.id,
          expected: d.target.revision,
          content: d.content,
          ...(d.name !== undefined ? { name: d.name.trim() || null } : {}),
        }
      : d.linked
        ? {
            kind: "moment_create_linked",
            understanding: d.linked.id,
            expected: d.linked.revision,
            content: d.content,
            ...(d.name !== undefined ? { name: d.name.trim() || null } : {}),
          }
        : {
            kind: "moment_create",
            content: d.content,
            ...(d.name !== undefined ? { name: d.name.trim() || null } : {}),
          };
  return d.target
    ? {
        kind: "u_revise",
        id: d.target.id,
        expected: d.target.revision,
        title: d.title.trim() || null,
        body: d.body,
        sources: d.sources,
      }
    : {
        kind: "u_create",
        title: d.title.trim() || null,
        body: d.body,
        sources: d.sources,
      };
}
export function valid(d: Draft): boolean {
  const body = d.kind === "moment" ? d.content : d.body;
  if (!body.trim() || body.includes("\0") || bytes(body) > 32768) return false;
  if (d.kind === "moment")
    return bytes((d.name ?? "").trim()) <= 256 && !d.name?.includes("\0");
  const ordinals = new Set<number>(),
    bound = new Set<string>();
  let starts = 0;
  for (const s of d.sources) {
    if (s.action === "keep") {
      const ref = d.target?.refs.find((r) => r.ordinal === s.ordinal);
      if (!ref || ordinals.has(s.ordinal)) return false;
      ordinals.add(s.ordinal);
      if (ref.role === "start") ++starts;
      if (ref.state === "bound" && ref.source) {
        if (bound.has(ref.source)) return false;
        bound.add(ref.source);
      }
    } else {
      if (!s.source || !s.revision || bound.has(s.source)) return false;
      bound.add(s.source);
      if (s.role === "start") ++starts;
    }
  }
  return (
    bytes(d.title.trim()) <= 256 &&
    !d.title.includes("\0") &&
    d.sources.length >= 1 &&
    d.sources.length <= 32 &&
    starts <= 1 &&
    (!!d.target || starts === 1)
  );
}
export function moveSource(
  sources: SourceChoice[],
  from: number,
  to: number,
): SourceChoice[] {
  if (from < 0 || to < 0 || from >= sources.length || to >= sources.length)
    return sources;
  const next = [...sources];
  const [item] = next.splice(from, 1);
  next.splice(to, 0, item);
  return next;
}
