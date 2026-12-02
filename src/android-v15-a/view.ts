import type { Understanding } from "./client";
// Exact02: display only the beginning of the CURRENT body, never persist an
// automatic title or summary. Bound by Unicode code points, not UTF-16 halves.
export function displayTitle(u: Understanding): string {
  return u.title ?? Array.from(u.body.trimStart()).slice(0, 36).join("");
}
