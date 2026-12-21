import React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, it } from "vitest";
import { Assistance, editDraft as step, type Editing } from "./Assistance";

const base: Editing = {
  body: " 我原本的文字\n",
  assistedBy: [],
  version: 4,
  binding: "u-r3",
};
const waiting = step(base, { type: "request", attempt: "t1" });
const receive = {
  type: "receive" as const,
  candidate: {
    attempt: "t1",
    binding: "u-r3",
    version: 4,
    text: "<script>fixture</script>",
  },
};
const preview = step(waiting, receive);
it("requires adoption and renders the preview as text", () => {
  expect(preview.body).toBe(base.body);
  expect(preview.assistedBy).toEqual([]);
  const html = renderToStaticMarkup(
    <Assistance value={preview} dispatch={() => {}} />,
  );
  expect(html).toContain("&lt;script&gt;");
  expect(html).not.toContain("<script>");
  expect(step(preview, { type: "dismiss" })).toEqual(base);
});
it("rejects late, duplicate and wrong-target results", () => {
  for (const state of [
    step(waiting, { type: "dismiss" }),
    step(waiting, { type: "invalidate", binding: "u-r4" }),
    step(waiting, { type: "edit", body: "x" }),
    preview,
  ])
    expect(step(state, receive)).toBe(state);
  for (const delta of [
    { version: 3 },
    { attempt: "t2" },
    { binding: "u-r4" },
    { text: "　" },
    { text: "字".repeat(12000) },
  ])
    expect(
      step(waiting, {
        type: "receive",
        candidate: { ...receive.candidate, ...delta },
      }).preview,
    ).toBeUndefined();
});
it("restores original bytes and authorship, prevents stale undo after edits", () => {
  const accepted = step(preview, { type: "adopt" });
  expect(accepted.assistedBy).toEqual(["t1"]);
  expect(accepted.body).toBe(receive.candidate.text);
  const undone = step(accepted, { type: "undo" });
  expect(undone.body).toBe(base.body);
  expect(undone.assistedBy).toEqual([]);
  const edited = step(accepted, { type: "edit", body: "補充" });
  expect(edited.assistedBy).toEqual(["t1"]);
  expect(step(edited, { type: "undo" })).toBe(edited);
});
