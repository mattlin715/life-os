import { describe, expect, it } from "vitest";
import { valid, request, moveSource, type Draft } from "./draft";
import type { SourceChoice, Understanding } from "./client";
const sources = (n: number): SourceChoice[] => Array.from({ length: n }, (_, i) => ({ action: "add", source: `source-${i}`, revision: `revision-${i}`, role: i === 0 ? "start" : "later" }));
const create = (n: number): Draft => ({ kind: "understanding", title: "", body: "synthetic view", sources: sources(n) });
describe("Android A draft contract", () => {
  it("accepts 32 distinct exact sources and rejects zero and 33", () => { expect(valid(create(32))).toBe(true); expect(valid(create(0))).toBe(false); expect(valid(create(33))).toBe(false); });
  it("counts removed sources and permits revisions without a start", () => {
    const target: Understanding = { id: "u", revision: "r", seq: 1, title: null, body: "mine", refs: [{ ordinal: 1, role: "later", state: "removed", source: null, revision: null }] };
    const d: Draft = { kind: "understanding", target, title: "", body: "still mine", sources: [{ action: "keep", ordinal: 1 }, ...sources(31).map(s => s.action === "add" ? { ...s, role: "later" as const } : s)] };
    expect(valid(d)).toBe(true); d.sources.push({ action: "add", source: "source-32", revision: "revision-32", role: "later" }); expect(valid(d)).toBe(false);
    d.sources = [{ action: "keep", ordinal: 1 }]; expect(valid(d)).toBe(true);
  });
  it("does not promote another selected source when the start is removed", () => {
    const d = create(2); if (d.kind !== "understanding") throw new Error(); d.sources = d.sources.slice(1); expect(valid(d)).toBe(false);
  });
  it("enforces UTF-8 limits and does not persist a fallback title", () => {
    const d = create(1); if (d.kind !== "understanding") throw new Error(); d.title = "字".repeat(85) + "a"; expect(valid(d)).toBe(true);
    d.title += "a"; expect(valid(d)).toBe(false); d.title = " "; const r = request(d); expect("title" in r && r.title).toBe(null);
    d.body = "字".repeat(10922) + "ab"; expect(valid(d)).toBe(true); d.body += "a"; expect(valid(d)).toBe(false);
  });
  it("submits exactly the visible selected order, without rewriting roles", () => {
    const d = create(3); if (d.kind !== "understanding") throw new Error(); d.sources = moveSource(d.sources, 0, 2);
    expect(d.sources.map(s => s.action === "add" ? s.source : "removed")).toEqual(["source-1", "source-2", "source-0"]);
    expect(d.sources[2]).toMatchObject({ role: "start" }); expect(request(d)).toMatchObject({ sources: d.sources });
  });
  it("does not turn an explicit follow-up into a revision", () => {
    const linked: Understanding = { id: "u", revision: "r", seq: 1, title: null, body: "mine", refs: [] };
    expect(request({ kind: "moment", content: "later", linked })).toEqual({ kind: "moment_create_linked", content: "later", understanding: "u", expected: "r" });
  });
});
