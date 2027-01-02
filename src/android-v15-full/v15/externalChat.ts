export const DISCUSSION_REMINDER_LABEL =
  "附上「陪我釐清、不下定論」的討論提醒";

export const DISCUSSION_REMINDER_TEXT =
  "以下是我在不同時間記下的片刻與補充，想請你幫我一起釐清想法、提出不同角度或反例；請先多問我問題，不要急著幫我下定論、貼人格標籤或直接給標準答案。";

export const EXTERNAL_CHAT_PRIVACY_NOTICE =
  "貼到外部聊天服務後，資料將離開 Life OS 且無法撤回；外部服務可能保存紀錄或用於模型訓練，也可能直接給建議或替你下結論。";

export const EXTERNAL_CHAT_CLIPBOARD_NOTICE =
  "複製後文字會暫存在裝置剪貼簿（鍵盤剪貼簿歷史也可能留存），貼完建議自行清除。";

export type ExportableKind = "moment" | "view" | "clarification";

export type ExportableItem = {
  key: string;
  kind: ExportableKind;
  label: string;
  date?: string;
  text: string;
};

/**
 * Pure one-way formatter for copying user-chosen text to an external chat tool.
 * Never includes internal IDs, revisions, credentials, reminders, or AI replies.
 */
export function formatDiscussionText(
  items: readonly ExportableItem[],
  includeReminder: boolean,
): string {
  const chosen = items.filter((item) => item.text.trim().length > 0);
  if (!chosen.length) return "";
  const counts: Record<ExportableKind, number> = {
    moment: 0,
    view: 0,
    clarification: 0,
  };
  const blocks: string[] = [];
  if (includeReminder) {
    blocks.push(DISCUSSION_REMINDER_TEXT);
  }
  for (const item of chosen) {
    counts[item.kind] += 1;
    const n = counts[item.kind];
    const heading =
      item.kind === "moment"
        ? `【片刻 ${n}${item.date ? ` · ${item.date}` : ""}】`
        : item.kind === "view"
          ? `【我當時的理解 ${n}】`
          : `【我的補充 ${n}】`;
    blocks.push(`${heading}\n${item.text}`);
  }
  return blocks.join("\n\n");
}
