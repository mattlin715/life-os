import { describe, expect, it } from "vitest";
import {
  DISCUSSION_REMINDER_LABEL,
  DISCUSSION_REMINDER_TEXT,
  EXTERNAL_CHAT_CLIPBOARD_NOTICE,
  EXTERNAL_CHAT_PRIVACY_NOTICE,
  formatDiscussionText,
  type ExportableItem,
} from "./externalChat";

describe("externalChat discussion text formatting", () => {
  const sample: ExportableItem[] = [
    {
      key: "m:a-moment-secret-id",
      kind: "moment",
      label: "週三散步",
      date: "2026-11-01",
      text: "走在河邊覺得節奏慢下來。\n也想到前一天開會的緊繃。",
    },
    {
      key: "u:u_secret_id",
      kind: "view",
      label: "我目前的理解",
      text: "我好像需要一點空白時間，才分得清楚急躁和在意。",
    },
    {
      key: "c:0",
      kind: "clarification",
      label: "我的補充 1",
      text: "  補充一句：其實不是討厭開會，是討厭沒有準備好。  ",
    },
  ];

  it("uses plain-language wording and never exposes internal mirror jargon", () => {
    const allCopy = [
      DISCUSSION_REMINDER_LABEL,
      DISCUSSION_REMINDER_TEXT,
      EXTERNAL_CHAT_PRIVACY_NOTICE,
      EXTERNAL_CHAT_CLIPBOARD_NOTICE,
      formatDiscussionText(sample, true),
    ].join("\n");
    expect(DISCUSSION_REMINDER_LABEL).toContain("陪我釐清");
    expect(DISCUSSION_REMINDER_LABEL).toContain("不下定論");
    expect(allCopy).not.toContain("鏡子");
    expect(allCopy).not.toContain("鏡像");
  });

  it("formats selected moments, views, and personal clarifications without reminder or internal keys", () => {
    const text = formatDiscussionText(sample, false);
    expect(text).toContain("【片刻 1 · 2026-11-01】");
    expect(text).toContain("走在河邊覺得節奏慢下來。\n也想到前一天開會的緊繃。");
    expect(text).toContain("【我當時的理解 1】");
    expect(text).toContain("我好像需要一點空白時間，才分得清楚急躁和在意。");
    expect(text).toContain("【我的補充 1】");
    expect(text).toContain("  補充一句：其實不是討厭開會，是討厭沒有準備好。  ");
    expect(text).not.toContain(DISCUSSION_REMINDER_TEXT);
    expect(text).not.toContain("a-moment-secret-id");
    expect(text).not.toContain("u_secret_id");
  });

  it("prepends the plain-language discussion reminder only when opted in", () => {
    const text = formatDiscussionText(sample, true);
    expect(text.startsWith(DISCUSSION_REMINDER_TEXT)).toBe(true);
    expect(text).toContain("【片刻 1 · 2026-11-01】");
  });

  it("returns an empty string when no non-empty items are selected", () => {
    expect(formatDiscussionText([], true)).toBe("");
    expect(
      formatDiscussionText(
        [{ key: "c:0", kind: "clarification", label: "我的補充 1", text: "   \n  " }],
        true,
      ),
    ).toBe("");
  });
});
