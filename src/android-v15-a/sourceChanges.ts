import type { Draft } from "./draft";
import type { Library } from "./library";
import type { Moment, Ref } from "./client";

// Indexed by original ordinal, never by the user's new display order.
// Keep only identities in a draft. Text always comes from an active read.
export type Reviewed = Record<number, string>;
export type Change = { ref: Ref; stamp: string; latest?: Moment };

function observations(d: Draft, data: Library): Change[] {
  if (d.kind !== "understanding" || !d.target) return [];
  const target = d.target;
  const live = data.thoughts.find(
    (t) => t.id === target.id && t.revision === target.revision,
  );
  if (!live) return []; // An obsolete target is handled by current(), never reconfirmed here.
  return live.refs.map((ref) => {
    const latest =
      ref.state === "bound"
        ? data.moments.find((m) => m.id === ref.source)
        : undefined;
    const stamp = JSON.stringify([
      ref.state,
      ref.source,
      ref.revision,
      latest?.revision,
    ]);
    return { ref, stamp, latest };
  });
}

export function atStart(d: Draft, data: Library): Reviewed {
  return Object.fromEntries(
    observations(d, data).map(({ ref, stamp }) => [ref.ordinal, stamp]),
  );
}

export function changes(d: Draft, data: Library, reviewed: Reviewed) {
  if (d.kind !== "understanding") return [];
  return observations(d, data).filter(
    ({ ref, stamp }) =>
      reviewed[ref.ordinal] !== stamp &&
      d.sources.some((s) => s.action === "keep" && s.ordinal === ref.ordinal),
  );
}
