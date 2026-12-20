import { expect, it } from "vitest";
import { atStart, changes } from "./sourceChanges";
import { snapshot } from "./flow";
import type { Writing, Library } from "./library";
import type { Understanding } from "./client";

const target: Understanding = {
  id: "u",
  revision: "r",
  seq: 1,
  title: null,
  body: "first",
  refs: [1, 2].map((ordinal) => ({
    ordinal,
    source: "m" + ordinal,
    revision: "a",
    state: "bound",
    role: ordinal === 1 ? "start" : "later",
  })),
};
const draft: Writing = {
  kind: "understanding",
  target,
  title: "",
  body: "revision",
  sources: [
    { action: "keep", ordinal: 2 },
    { action: "keep", ordinal: 1 },
  ],
};
function view(a: string, b: string): Library {
  return {
    thoughts: [target],
    moments: [a, b].map((revision, index) => ({
      id: "m" + (index + 1),
      content: "synthetic",
      revision,
      created_at: "",
      updated_at: "",
    })),
  };
}
it("tracks original ordinals even after reordering and confirms each changed head separately", () => {
  const before = atStart(draft, view("a", "a"));
  const both = changes(draft, view("b", "b"), before);
  expect(both.map((x) => x.ref.ordinal)).toEqual([1, 2]);
  const firstOnly = { ...before, 1: both[0].stamp };
  expect(
    changes(draft, view("b", "b"), firstOnly).map((x) => x.ref.ordinal),
  ).toEqual([2]);
  expect(changes(draft, view("c", "b"), firstOnly)).toHaveLength(2);
});
it("explicit removal of a drifted keep never binds a replacement", () => {
  const before = atStart(draft, view("a", "a"));
  const without = { ...draft, sources: draft.sources.slice(0, 1) };
  expect(changes(without, view("b", "a"), before)).toEqual([]);
  expect(without.sources).toEqual([{ action: "keep", ordinal: 2 }]);
});
it("captures an independent immutable copy of every submitted source and target", () => {
  const copy = snapshot(draft);
  expect(copy.target).not.toBe(target);
  expect(Object.isFrozen(copy.target!.refs[0])).toBe(true);
  expect(Object.isFrozen(copy.sources[0])).toBe(true);
  expect(() => copy.sources.pop()).toThrow();
  expect(() => {
    copy.title = "replacement";
  }).toThrow();
});
