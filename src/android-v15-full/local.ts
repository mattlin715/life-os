import type { Prefs } from "../android-v15-a/Preferences";
export type StoredPrefs = Omit<Prefs, "invite"> & {
  generation: number;
  last_review_day: string | null;
};
type Target = { id: string; expected: string; generation: number };
export type AnswerChange = {
  kind: "review_answer";
  id: string;
  proof: string;
  edit: { action: "correct"; body: string } | { action: "delete" };
};
export type LocalChange =
  | AnswerChange
  | ({ kind: "set_preferences" } & StoredPrefs)
  | ({ kind: "set_moment_flags"; skipped: boolean } & Target)
  | ({
      kind: "set_view_flags";
      paused: boolean;
      reminder: string | null;
    } & Target);
export type LocalState = {
  preferences: StoredPrefs | null;
  moments: Record<string, { generation: number; skipped: boolean }>;
  views: Record<
    string,
    { generation: number; paused: boolean; reminder: string | null }
  >;
};
export const emptyLocal: LocalState = {
  preferences: null,
  moments: {},
  views: {},
};
export function toSettings(
  p: Prefs,
  prev: StoredPrefs | null,
  last = prev?.last_review_day ?? null,
): LocalChange {
  const { tone, font, locale, frequency, days } = p;
  return {
    kind: "set_preferences",
    tone,
    font,
    locale,
    frequency,
    days,
    generation: prev?.generation ?? 0,
    last_review_day: last,
  };
}
