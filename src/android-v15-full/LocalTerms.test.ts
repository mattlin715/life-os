import { expect, it } from "vitest";
import { defaults } from "../android-v15-a/Preferences";
import { validTerms, type Term } from "./LocalTerms";
import { toSettings } from "./local";
const feeling = (term: string): Term => ({
  facet: "emotion",
  term,
  counterpart: "",
});
const pair = (term: string, counterpart: string): Term => ({
  facet: "value_conflict",
  term,
  counterpart,
});
it("allows different feelings together and handles missing values without inference", () => {
  expect(validTerms([])).toBe(true);
  expect(validTerms([feeling("期待"), feeling("不安")])).toBe(true);
  for (const item of ["", " ", " 不安", "字".repeat(41)])
    expect(validTerms([feeling(item)])).toBe(false);
  expect(validTerms([feeling("🌱".repeat(40))])).toBe(true);
});
it("treats opposite order as one conflict and refuses equal or incomplete pairs", () => {
  expect(validTerms([pair("A", "B")])).toBe(true);
  expect(validTerms([pair("A", "B"), pair("B", "A")])).toBe(false);
  expect(validTerms([pair("A", "")])).toBe(false);
  expect(validTerms([pair("A", "A")])).toBe(false);
});
it("enforces limits per facet", () => {
  const eight = Array.from({ length: 8 }, (_, i) => feeling(String(i)));
  expect(validTerms([...eight, pair("A", "B")])).toBe(true);
  expect(validTerms([...eight, feeling("8")])).toBe(false);
});
it("persists only display preference across changes without accepting or sharing", () => {
  expect(toSettings(defaults, null)).toMatchObject({ expand_references: true });
  const change = toSettings(
    { ...defaults, days: 14 },
    {
      ...defaults,
      generation: 3,
      last_review_day: null,
      expand_references: false,
    },
  );
  expect(change).toMatchObject({
    days: 14,
    expand_references: false,
    generation: 3,
  });
  expect(Object.keys(change).sort()).toEqual([
    "days",
    "expand_references",
    "font",
    "frequency",
    "generation",
    "kind",
    "last_review_day",
    "locale",
    "tone",
  ]);
});
