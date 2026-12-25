import {
  client,
  type Moment,
  type Understanding,
} from "../../android-v15-a/client";
import { day, library } from "../../android-v15-a/library";
import { displayTitle } from "../../android-v15-a/view";
import { invoke } from "@tauri-apps/api/core";
import { defaults } from "../../android-v15-a/Preferences";
import type { LocalState } from "../local";

export const call = <T>(op: string, args: object = {}) =>
  invoke<T>("v15_core", { request: { op, ...args } });
export const themes = ["sky", "dawn", "peach", "white", "black", "gray"];
export const fonts = ["noto", "huninn", "wenkai"];
export function preferences(local: LocalState) {
  const p = local.preferences ?? { ...defaults, font: 1 };
  return {
    locale: p.locale,
    theme: themes[p.tone],
    font: fonts[p.font],
    days: p.days,
    frequency: p.frequency,
  };
}
export function stamp(date = new Date(), locale = "zh-TW") {
  const dateText =
    locale === "zh-TW"
      ? day(date).slice(5).replace("-", "/")
      : new Intl.DateTimeFormat(locale, {
          month: "short",
          day: "numeric",
        }).format(date);
  return dateText + " " + date.toTimeString().slice(0, 5);
}
type Answer = {
  record: string;
  id: string;
  question: string | null;
  answer: string;
  at: string;
  revision: string;
  current: boolean;
};
function momentRow(m: Moment, flags: LocalState) {
  const created = new Date(m.created_at);
  return {
    id: m.id,
    revision: m.revision,
    iso: day(created),
    date: stamp(created, flags.preferences?.locale),
    title: m.name || Array.from(m.content.trim()).slice(0, 16).join(""),
    text: m.content,
    skipReview: !!flags.moments[m.id]?.skipped,
    linkedInsightId: m.links?.[0]?.understanding ?? null,
    linkedInsightRevision: m.links?.[0]?.revision ?? null,
  };
}
function ideaRow(u: Understanding) {
  return {
    title: displayTitle(u),
    text: u.body,
    assisted: u.author === "adopted_ai" || u.author === "assisted",
  };
}
// Resolve the exact historical text, never the current text by ID alone.
// Query only the user-facing library. The complete export is never a UI cache.
export async function readRecords(
  sessionAnswers: ReadonlyMap<string, string> = new Map(),
) {
  const data = await library(client),
    local = await client.local!();
  const moments = data.moments.map((m) => momentRow(m, local));
  const byRevision = new Map(moments.map((m) => [m.revision, m]));
  async function resolve(id: string, revision: string) {
    const cached = byRevision.get(revision);
    if (cached?.id === id) return cached;
    const m = await client.moment(id, revision);
    if (m.id !== id || m.revision !== revision) throw Error("source_changed");
    const item = momentRow(m, local);
    byRevision.set(revision, item);
    return item;
  }
  // Only resolve an exact answer from this source revision. A correction,
  // removal or missing edge must never pick up the latest answer by proximity.
  const pairs = new Map<string, Answer[]>();
  async function answerFor(u: Understanding) {
    const bound = u.references?.find(
      (r) => r.state === "bound" && r.answer_revision,
    );
    const id =
      bound?.state === "bound"
        ? bound.answer_revision
        : sessionAnswers.get(u.revision);
    if (!id || u.refs.length !== 1) return {};
    const ref = u.refs[0];
    const m = data.moments.find((row) => row.id === ref.source);
    if (!m || ref.state !== "bound") return {};
    if (!pairs.has(m.id)) pairs.set(m.id, await answers(m));
    const pair = pairs
      .get(m.id)
      ?.find((row) => row.id === id && row.revision === ref.revision);
    return pair
      ? { answerId: pair.id, question: pair.question, answer: pair.answer }
      : {};
  }
  async function origin(u: Understanding) {
    const sources = [];
    for (const ref of u.refs) {
      if (ref.state === "removed" || !ref.source || !ref.revision) {
        sources.push({
          id: "removed-" + u.revision + "-" + ref.ordinal,
          deleted: true,
          title: "已刪除的片刻",
          text: "",
          date: "",
        });
      } else sources.push(await resolve(ref.source, ref.revision));
    }
    const references =
      u.references?.flatMap((r) =>
        r.state === "bound" ? [r.reference.text] : [],
      ) ?? [];
    return {
      key: u.revision,
      explorationId: u.revision,
      date: stamp(new Date(u.saved_at!), local.preferences?.locale),
      order: Date.parse(u.saved_at!),
      sources,
      bases: [],
      ...(await answerFor(u)),
      keepAi: !!references.length,
      response: references.join("\n"),
      understanding: u.body,
      understandingTitle: displayTitle(u),
    };
  }
  const insights = [];
  for (const u of data.thoughts) {
    const older: Understanding[] = [];
    let current = u;
    while (current.predecessor) {
      const prev = await client.understanding(u.id, current.predecessor);
      if (
        prev.id !== u.id ||
        prev.revision !== current.predecessor ||
        prev.seq >= current.seq
      )
        throw Error("invalid_chain");
      older.unshift(prev);
      current = prev;
    }
    const origins = [];
    for (const row of [...older, u]) origins.push(await origin(row));
    const flags = local.views[u.id];
    insights.push({
      ...ideaRow(u),
      id: u.id,
      revision: u.revision,
      createdIso: day(u.created_at!),
      updatedIso: day(u.saved_at!),
      sequence: Date.parse(u.saved_at!),
      updated: stamp(new Date(u.saved_at!), local.preferences?.locale),
      paused: !!flags?.paused,
      action: flags?.reminder ?? "",
      versions: older.map(ideaRow),
      origins,
    });
  }
  return { data, local, moments, insights };
}
export async function answers(m: Moment) {
  return call<Answer[]>("answers", {
    target: { id: m.id, revision: m.revision },
  });
}
