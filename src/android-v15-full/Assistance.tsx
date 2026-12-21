import React from "react";

// Local editing only. Native approval and retention decisions are separate.
// The binding changes on every source/target edit, navigation or invalidation.
type Text = { body: string; assistedBy: readonly string[] };
type Candidate = {
  attempt: string;
  binding: string;
  version: number;
  text: string;
};
export type Editing = Text & {
  binding: string;
  version: number;
  pending?: string;
  preview?: Candidate;
  before?: Text;
};
export type Action =
  | { type: "edit"; body: string }
  | { type: "request"; attempt: string }
  | { type: "receive"; candidate: Candidate }
  | { type: "dismiss" | "adopt" | "undo" }
  | { type: "invalidate"; binding: string };

export function editDraft(s: Editing, a: Action): Editing {
  switch (a.type) {
    case "edit":
      return {
        binding: s.binding,
        version: s.version + 1,
        body: a.body,
        assistedBy: s.assistedBy,
      };
    case "request":
      if (s.pending || s.preview || !a.attempt) return s;
      return { ...s, pending: a.attempt };
    case "receive": {
      const c = a.candidate;
      if (!s.pending || c.attempt !== s.pending) return s;
      if (
        c.binding !== s.binding ||
        c.version !== s.version ||
        !c.text.trim() ||
        new TextEncoder().encode(c.text).length > 32768
      )
        return { ...s, pending: undefined };
      return { ...s, pending: undefined, preview: { ...c } };
    }
    case "dismiss":
      return { ...s, pending: undefined, preview: undefined };
    case "adopt":
      if (
        !s.preview ||
        s.preview.version !== s.version ||
        s.preview.binding !== s.binding
      )
        return s;
      return {
        version: s.version + 1,
        binding: s.binding,
        body: s.preview.text,
        assistedBy: [s.preview.attempt],
        before: { body: s.body, assistedBy: s.assistedBy },
      };
    case "undo":
      if (!s.before || s.pending || s.preview) return s;
      return { ...s.before, version: s.version + 1, binding: s.binding };
    case "invalidate":
      return {
        body: s.body,
        assistedBy: s.assistedBy,
        version: s.version + 1,
        binding: a.binding,
      };
  }
}

export function Assistance({
  value,
  dispatch,
}: {
  value: Editing;
  dispatch: (a: Action) => void;
}) {
  if (value.preview)
    return (
      <section className="panel">
        <small>AI 起草 · 還沒有採用</small>
        <p className="prose">{value.preview.text}</p>
        <p>
          採用會換掉現在的文字，可以先復原再改。這一步不會保存理解或接受假設。
        </p>
        <button onClick={() => dispatch({ type: "adopt" })}>用這份草稿</button>
        <button className="link" onClick={() => dispatch({ type: "dismiss" })}>
          保留自己的文字
        </button>
      </section>
    );
  return (
    <>
      {value.assistedBy.length > 0 && <small>這份文字有 AI 協助起草</small>}
      {value.before && !value.pending && (
        <button className="link" onClick={() => dispatch({ type: "undo" })}>
          復原採用前的文字
        </button>
      )}
    </>
  );
}
