import { expect, it } from "vitest";
import { matchesDisclosure } from "./reviewPacket";
import { reviewText } from "./reviewText";

const range = {
  from: "2026-11-01",
  through: "2026-11-03",
  offset_minutes: 480,
  relevant: true,
};
const pins = ["a-moment-1", "a-moment-2", "a-moment-3", "cr_4", "cr_5"].map(
  (id, i) => ({ id, revision: "r" + i }),
);
const purpose = "change_review";
const sources = pins.map((pin, i) => ({
  pin,
  alias: "a" + i,
  at: "2026-11-02T11:10:00Z",
  body: "甲\n乙 🐈 " + i,
  parent: i >= 3 ? "r" + (i - 3) : undefined,
}));
const items = sources.map((s, i) => ({
  alias: s.alias,
  text: s.body,
  recordedAt: s.at,
  author: "user",
  kind: i >= 3 ? "answer" : "moment",
  parent: s.parent ? "a" + (i - 3) : undefined,
}));
function packet(changes: object = {}) {
  const text =
    "rules\n" + JSON.stringify({ purpose, sources: items, range, ...changes });
  return {
    provider: "Gemini",
    model: "gemini-3.1-flash-lite",
    token: "example",
    offline: true,
    sources,
    purpose,
    body: JSON.stringify({ contents: [{ role: "user", parts: [{ text }] }] }),
  };
}
it("compares the exact displayed sources with a frozen native preview", () => {
  const p = packet();
  const before = JSON.stringify(p);
  expect(matchesDisclosure(p, pins, purpose, range)).toBe(true);
  expect(JSON.stringify(p)).toBe(before);
  expect(matchesDisclosure(p, [...pins].reverse(), purpose, range)).toBe(false);
  expect(matchesDisclosure(p, pins, "view_draft", range)).toBe(false);
  expect(
    matchesDisclosure(p, pins, purpose, { ...range, offset_minutes: 0 }),
  ).toBe(false);
});
it.each([
  { text: "改寫" },
  { author: "ai" },
  { kind: "view" },
  { parent: "a1" },
  { alias: "a1" },
  { recordedAt: "2025" },
])("refuses inconsistent answer metadata %o", (change) => {
  const rows = items.map((item, i) =>
    i === 3 ? { ...item, ...change } : item,
  );
  expect(
    matchesDisclosure(packet({ sources: rows }), pins, purpose, range),
  ).toBe(false);
});
it.each([
  { body: "{" },
  { provider: "Other" },
  { model: "Other" },
  { offline: null },
  { token: "" },
  { sources: sources.slice(1) },
])("refuses an incomplete or substituted envelope %#", (change) => {
  expect(
    matchesDisclosure(
      { ...packet(), ...change } as ReturnType<typeof packet>,
      pins,
      purpose,
      range,
    ),
  ).toBe(false);
});
it.each(["zh-TW", "en", "ja"])(
  "distinguishes local and irrevocable consent in %s",
  (locale) => {
    const t = reviewText(locale);
    expect(t.confirmOffline).not.toBe(t.confirm);
    expect(t.simulation).toContain("Google");
    expect(t.policy).toMatch(/無法撤回|cannot recall|取り消せません/);
    expect(t.policy).toMatch(/人工審閱|human review|人による確認/);
    expect(Object.values(t).every((v) => v.trim())).toBe(true);
  },
);
it("does not trust a changed body or extra hidden context", () => {
  const stale = pins.map((p, i) =>
    i === 0 ? { ...p, text: "different text" } : p,
  );
  expect(matchesDisclosure(packet(), stale, purpose, range)).toBe(false);
  expect(
    matchesDisclosure(
      packet({ history: ["not selected"] }),
      pins,
      purpose,
      range,
    ),
  ).toBe(false);
  const rows = items.map((s, i) => (i === 0 ? { ...s, extra: "private" } : s));
  expect(
    matchesDisclosure(packet({ sources: rows }), pins, purpose, range),
  ).toBe(false);
});

it("binds the exact dialogue round, authorship, role and chosen notes to the disclosed wire", () => {
  const turn = { round: 3, notes: ["只附這次"] };
  const selected = pins.slice(0,2);
  const check = (change: object = {}, metadata: object = {}) => {
    const p = {
      ...packet({
        purpose:"tension_review", sources:items.slice(0,2),range:undefined,
        dialogue:{...turn, author:"user",role:"clarification",...change}
      }),
      ...turn,
      purpose:"tension_review", sources:sources.slice(0,2),
      ...metadata
    };
    expect(matchesDisclosure(p,selected,p.purpose)).toBe(false);
    return matchesDisclosure(p,selected,p.purpose,undefined,turn);
  };
  expect(check()).toBe(true);
  for(const mismatch of [
    {round:2},{author:"ai"},{role:"event"},{question:"prior"},
    {notes:["前次補充","只附這次"]},{notes:[]},
  ]) expect(check(mismatch)).toBe(false);
  expect(check({}, {notes:["替換"]})).toBe(false);
  expect(check({}, {round:2})).toBe(false);
});
