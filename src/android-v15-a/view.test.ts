import { expect, it } from "vitest";
import { displayTitle, storageFailureCode } from "./view";
import type { Understanding } from "./client";
it("derives a bounded display name from current body without writing a title", () => {
  const u: Understanding = { id: "u", revision: "r", seq: 1, title: null, body: "  本人當下的理解".repeat(10), refs: [] };
  const before = JSON.stringify(u); expect(displayTitle(u)).toBe(Array.from(u.body.trimStart()).slice(0, 36).join("")); expect(JSON.stringify(u)).toBe(before);
});
it("preserves explicit titles and does not split a surrogate pair", () => {
  const u: Understanding = { id: "u", revision: "r", seq: 1, title: "本人命名", body: "🙂".repeat(40), refs: [] };
  expect(displayTitle(u)).toBe("本人命名"); expect(Array.from(displayTitle({ ...u, title: null }))).toHaveLength(36);
});
it("shows the exact bounded native startup code from Tauri or a wrapped error", () => {
  expect(storageFailureCode("a_root_path_preserved")).toBe("a_root_path_preserved");
  expect(storageFailureCode(new Error("a_private_path_unavailable"))).toBe("a_private_path_unavailable");
});
it("does not disclose arbitrary IPC errors, paths or data in the UI", () => {
  for (const error of [null, {}, new Error("SQL error: private content"), "/data/user/0/private", "x".repeat(129)]) {
    expect(storageFailureCode(error)).toBe("startup_error_unclassified");
  }
});
