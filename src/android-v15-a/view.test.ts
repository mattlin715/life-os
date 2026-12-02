import { expect, it } from "vitest";
import { displayTitle } from "./view";
import type { Understanding } from "./client";
it("derives a bounded display name from current body without writing a title", () => {
  const u: Understanding = { id: "u", revision: "r", seq: 1, title: null, body: "  本人當下的理解".repeat(10), refs: [] };
  const before = JSON.stringify(u); expect(displayTitle(u)).toBe(Array.from(u.body.trimStart()).slice(0, 36).join("")); expect(JSON.stringify(u)).toBe(before);
});
it("preserves explicit titles and does not split a surrogate pair", () => {
  const u: Understanding = { id: "u", revision: "r", seq: 1, title: "本人命名", body: "🙂".repeat(40), refs: [] };
  expect(displayTitle(u)).toBe("本人命名"); expect(Array.from(displayTitle({ ...u, title: null }))).toHaveLength(36);
});
