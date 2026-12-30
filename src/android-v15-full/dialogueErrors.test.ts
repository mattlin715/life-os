import { describe, expect, it } from "vitest";
import { reviewText } from "./v15/reviewText";

const failures = [
  "core_dialogue_sources", "core_dialogue_quote", "core_dialogue_notes",
  "core_dialogue_question", "core_dialogue_hypotheses", "core_dialogue_prose",
  "core_dialogue_envelope", "core_dialogue_blocked", "core_dialogue_format",
  "core_output_capacity",
] as const;

describe("Gemini response failures", () => {
  for (const [language, keepKey, noRetry] of [
    ["zh-TW", "不必重設金鑰", "沒有自動重送"],
    ["en", "Keep your key", "No automatic retry"],
    ["ja", "キーの再設定は不要", "自動再送もしていません"],
  ]) {
    it(`distinguishes the reasons and explains what happened in ${language}`, () => {
      const labels = reviewText(language);
      const messages = failures.map(key => labels[key]);
      expect(new Set(messages).size).toBe(failures.length);
      for (const message of messages) {
        expect(message).toContain(keepKey);
        expect(message).toContain(noRetry);
        expect(message).not.toMatch(/調整選取|減少片刻|MAX_TOKENS|core_/);
        expect(message).not.toEqual(labels.core_access_refused);
        expect(message).not.toEqual(labels.core_quota);
      }
    });
  }
});
