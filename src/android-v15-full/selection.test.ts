import { describe, it, expect } from "vitest";
import {
  compare,
  emptyFilter,
  find,
  identity,
  key,
  related,
  select,
} from "./selection";
import type { Understanding } from "../android-v15-a/client";
const at = "2026-11-02T12:15:00";
const m = {
  id: "m",
  revision: "1",
  created_at: at,
  updated_at: at,
  content: "主管提起ＡＢＣ，我擔心速度和安全。",
};
const u: Understanding = {
  id: "u",
  revision: "2",
  created_at: at,
  seq: 2,
  title: "散步",
  body: "這是我現在的想法",
  refs: [
    { ordinal: 1, role: "start", state: "bound", source: "m", revision: "1" },
  ],
};
const v = { ...u, id: "v" },
  w = { ...u, id: "w" };
const data = { moments: [m], thoughts: [u, v, w] };
describe("explicit local selection", () => {
  it("searches only exact current content, showing reasons for each dimension", () => {
    const f = {
      ...emptyFilter,
      topic: "abc",
      emotion: "擔心",
      relationship: "主管",
      firstValue: "速度",
      secondValue: "安全",
      from: "2026-11-02",
      to: "2026-11-02",
    };
    expect(find([m, u], f, []).rows[0].reasons).toHaveLength(6);
    for (const k of [
      "topic",
      "emotion",
      "relationship",
      "firstValue",
      "secondValue",
    ])
      expect(find([m], { ...f, [k]: "沒有的字" }, []).rows).toEqual([]);
    expect(find([m], { ...f, from: "", to: "2026-11-01" }, []).rows).toEqual(
      [],
    );
    expect(find([m], { ...f, to: "", from: "2026-11-03" }, []).rows).toEqual(
      [],
    );
    expect(find([m], f, ["m"]).rows).toEqual([]);
    const privateItem = { ...m, content: "", note: "主管" };
    expect(
      find([privateItem], { ...emptyFilter, relationship: "主管" }, []).rows,
    ).toEqual([]);
  });
  it("never falls back to full history on malformed dates or missing conflict terms", () => {
    for (const f of [
      { to: "2026-02-30" },
      { from: "2026-02-28", to: "2026-02-20" },
      { firstValue: "速度" },
      { firstValue: "Ａ", secondValue: "a" },
    ])
      expect(() => find([m], { ...emptyFilter, ...f }, [])).toThrow();
    expect(find(Array(11).fill(m), emptyFilter, []).rows).toHaveLength(10);
  });
  it("keeps manual and overlapping provenance and withdraws an individual from all groups", () => {
    const refs = [identity(m), identity(v)];
    const a = select(
      select([], refs.slice(0, 1), "manual", true),
      refs,
      "groupA",
      true,
    );
    const b = select(a, refs, "groupB", true);
    const c = select(b, refs, "groupA", false);
    expect(c.map((p) => p.owners)).toEqual([["manual", "groupB"], ["groupB"]]);
    expect(select(c, refs, "groupB", false).map((p) => p.ref)).toEqual([
      identity(m),
    ]);
    expect(select(c, refs, "manual", false)).toEqual([]);
    expect(
      select(
        [],
        Array.from({ length: 33 }, (_, i) => ({ ...refs[0], id: String(i) })),
        "manual",
        true,
      ),
    ).toHaveLength(33);
  });
  it("only brings one direct level, excluding paused, changed or removed sources", () => {
    const edges = [
      { parent: identity(u), child: identity(v) },
      { parent: identity(v), child: identity(w) },
    ];
    expect(related(u, data, [], edges)).toEqual([identity(m), identity(v)]);
    expect(related(u, data, ["m", "v"], edges)).toEqual([]);
    expect(
      related(u, { ...data, moments: [{ ...m, revision: "3" }] }, [], edges),
    ).toEqual([identity(v)]);
    expect(
      related(
        {
          ...u,
          refs: [
            { ...u.refs[0], state: "removed", revision: null, source: null },
          ],
        },
        data,
        [],
        [],
      ),
    ).toEqual([]);
  });
  it("rejects drift instead of substituting a new revision, including a changed view", () => {
    const picks = select([], [identity(u), identity(m)], "manual", true);
    expect(compare(data, picks).map((i) => i.id)).toEqual(["u", "m"]);
    expect(() =>
      compare({ ...data, thoughts: [{ ...u, revision: "3" }] }, picks),
    ).toThrow();
    expect(() => compare({ ...data, moments: [] }, picks)).toThrow();
    expect(key(identity(u))).not.toEqual(
      key(identity({ ...u, revision: "3" })),
    );
  });
});

import { due } from "./selection";
it("schedules invitations by calendar date, clamps leap day and allows opt out", () => {
  const last = new Date(2024, 0, 31, 22);
  expect(due("off", null)).toBe(false);
  expect(due("week", null)).toBe(true);
  expect(due("week", last, new Date(2024, 1, 7))).toBe(true);
  expect(due("twoWeeks", last, new Date(2024, 1, 13))).toBe(false);
  expect(due("twoWeeks", last, new Date(2024, 1, 14))).toBe(true);
  expect(due("month", last, new Date(2024, 1, 28))).toBe(false);
  expect(due("month", last, new Date(2024, 1, 29))).toBe(true);
});

import { withdraw } from "./selection";
it("removes children of a paused selection only when no other owner remains", () => {
  const group = select(
    select([], [identity(u)], "manual", true),
    [identity(m), identity(v)],
    key(identity(u)),
    true,
  );
  const manual = select(group, [identity(m)], "manual", true);
  expect(withdraw(manual, [identity(u)])).toEqual([
    { ref: identity(m), owners: ["manual"] },
  ]);
});
