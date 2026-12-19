import { expect, it } from "vitest";
import type { AClient, Moment, Understanding } from "./client";
import {
  clean,
  current,
  day,
  library,
  matches,
  recent,
  remove,
  toggle,
  unchanged,
  type Writing,
} from "./library";
import { valid } from "./draft";

function moment(n: number): Moment {
  return {
    id: "m" + n,
    revision: "v" + n,
    content: n === 23 ? "Ｆoo 最後一頁" : "合成 " + n,
    created_at: new Date(2026, 10, n + 1, 0, 2).toISOString(),
    updated_at: "2026-12-01T00:00:00Z",
  };
}
const thought: Understanding = {
  id: "u",
  seq: 2,
  title: "新版",
  body: "現在的想法",
  revision: "ur",
  created_at: "2026-10-03T05:00:00Z",
  saved_at: "2026-11-20T05:00:00Z",
  refs: [
    {
      ordinal: 1,
      role: "start",
      state: "removed",
      source: null,
      revision: null,
    },
  ],
};
const fresh: Writing = {
  kind: "understanding",
  body: "尚不確定",
  title: "",
  sources: [],
};

it("searches every current cursor page including full-width matches off screen", async () => {
  const rows = Array.from({ length: 24 }, (_, i) => moment(i));
  const store = {
    moments: async (cursor: string | null) => ({
      items: rows.slice(Number(cursor), Number(cursor) + 10),
      cursor: Number(cursor) < 20 ? String(Number(cursor) + 10) : null,
    }),
    understandings: async (cursor: string | null) => ({
      ids: cursor ? ["u"] : ["v"],
      cursor: cursor ? null : "next",
    }),
    understanding: async (id: string) => ({ ...thought, id }),
  } as AClient;
  const data = await library(store);
  expect(data.thoughts.map((x) => x.id)).toEqual(["v", "u"]);
  expect(
    data.moments.filter((m) => matches(m, { ...clean, query: "FoO" }, false)),
  ).toEqual([moment(23)]);
});
it("compares inclusive local calendar dates across midnight and year end", () => {
  expect(recent(7, new Date(2027, 0, 2, 0, 1)).from).toBe("2026-12-27");
  expect(day(new Date(2026, 11, 31, 23, 59))).toBe("2026-12-31");
  expect(
    matches(
      moment(3),
      { ...clean, from: "2026-11-04", to: "2026-11-04" },
      false,
    ),
  ).toBe(true);
  expect(matches(moment(3), { ...clean, to: "2026-11-03" }, false)).toBe(false);
  expect(matches(thought, { ...clean, from: "2026-11-01" }, false)).toBe(true);
  expect(
    matches(thought, { ...clean, created: true, from: "2026-11-01" }, false),
  ).toBe(false);
  expect(matches(thought, { ...clean, visibility: "active" }, true)).toBe(
    false,
  );
  expect(
    matches(thought, { ...clean, visibility: "paused", query: "新版" }, true),
  ).toBe(true);
});
it("keeps source order and exactly one initial start, with a hard 32 limit", () => {
  let d = fresh;
  for (let i = 0; i < 33; i++) d = toggle(d, moment(i));
  expect(d.sources).toHaveLength(32);
  expect(valid(d)).toBe(true);
  d = remove(d, 0);
  expect(d.sources[0]).toMatchObject({ source: "m1", role: "start" });
  expect(valid(d)).toBe(true);
  expect(current(d, { moments: [], thoughts: [] })).toBe(false);
});
it("distinguishes removed history from a new selection and avoids no-op revisions", () => {
  const d: Writing = {
    ...fresh,
    body: thought.body,
    title: thought.title!,
    target: thought,
    sources: [{ action: "keep", ordinal: 1 }],
  };
  expect(unchanged(d)).toBe(true);
  expect(valid(d)).toBe(true);
  expect(unchanged(toggle(d, moment(2)))).toBe(false);
  expect(toggle(d, moment(2)).sources[1]).toMatchObject({ role: "later" });
  expect(
    current(
      { kind: "moment", linked: thought, content: "後來" },
      { moments: [], thoughts: [{ ...thought, revision: "other" }] },
    ),
  ).toBe(false);
});
