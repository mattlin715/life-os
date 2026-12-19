import type { Understanding } from "./client";
// Exact02: display only the beginning of the CURRENT body, never persist an
// automatic title or summary. Bound by Unicode code points, not UTF-16 halves.
export function displayTitle(u: Understanding): string {
  return u.title ?? Array.from(u.body.trimStart()).slice(0, 36).join("");
}

// Display only bounded native code identifiers, never arbitrary IPC messages,
// SQL, filesystem paths or user content. This does not retry or change admission.
export function storageFailureCode(error: unknown): string {
  const value = typeof error === "string" ? error : error instanceof Error ? error.message : "";
  return /^[a-z][a-z0-9_:]{0,127}$/.test(value) ? value : "startup_error_unclassified";
}
