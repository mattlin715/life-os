import React, { useEffect, useMemo, useRef, useState } from "react";
import {
  client,
  type AClient,
  type Moment,
  type Operation,
  type Request,
  type Understanding,
} from "./client";
import { atStart, changes } from "./sourceChanges";
import { AFlow, snapshot, type Prepared } from "./flow";
import { type Draft, request, valid } from "./draft";
import {
  day,
  clean,
  current,
  unchanged,
  excerpt,
  library,
  matches,
  recent,
  type Library,
} from "./library";
import { displayTitle, storageFailureCode } from "./view";
import { useRoute } from "./route";
import { Directory, Row } from "./Directory";
import { Editor, description, type Work } from "./Editor";
import { ThoughtReader, MomentReader } from "./Readers";
import { defaults, Preferences, Reminder } from "./Preferences";
import { Results, Removal, labels } from "./Results";
import "./android-a.css";

import {
  Review,
  startSelection,
  type Session,
} from "../android-v15-full/Review";
import { TermEditor } from "../android-v15-full/LocalTerms";
import { Companion } from "../android-v15-full/Companion";
import { Settings } from "../android-v15-full/Settings";
import {
  due,
  exact,
  withdraw,
  identity,
  type Item,
} from "../android-v15-full/selection";
import {
  emptyLocal,
  toSettings,
  type LocalChange,
  type LocalState,
} from "../android-v15-full/local";
const full = import.meta.env.VITE_LIFE_OS_FULL === "1";
const nav = [
  ["home", "今天"],
  ["moments", "回看"],
  ["understandings", "我的理解"],
] as const;
const empty: Library = { moments: [], thoughts: [] };
const writing = (
  target?: Understanding,
): Extract<Draft, { kind: "understanding" }> => ({
  kind: "understanding",
  title: target?.title ?? "",
  body: target?.body ?? "",
  target,
  sources:
    target?.refs.map((r) => ({ action: "keep", ordinal: r.ordinal })) ?? [],
});
function depends(d: Draft, id: string) {
  if (d.target?.id === id) return true;
  if (d.kind === "moment")
    return d.linked?.id === id || d.linked?.refs.some((r) => r.source === id);
  return (
    d.sources.some((s) => s.action === "add" && s.source === id) ||
    d.target?.refs.some((r) => r.source === id)
  );
}
export function AndroidAApp({ store = client }: { store?: AClient }) {
  const flow = useMemo(() => new AFlow(store), [store]);
  const { route, key, go, back, active } = useRoute();
  const [data, setData] = useState(empty);
  const [ops, setOps] = useState<Operation[]>([]);
  const [ready, setReady] = useState(false);
  const [failure, setFailure] = useState("");
  const [notice, say] = useState("");
  const [generation, refresh] = useState(0);
  useEffect(() => {
    const clear = () => say("");
    window.addEventListener("popstate", clear);
    return () => window.removeEventListener("popstate", clear);
  }, []);
  const [busy, setBusy] = useState(false);
  const locked = useRef(false);
  const [preview, setPreview] = useState<Prepared | null>(null);
  const [drafts, setDrafts] = useState<Work[]>([]);
  const next = useRef(0);
  const [mf, setMf] = useState(clean),
    [uf, setUf] = useState(clean);

  const [prefs, setPrefs] = useState(defaults);
  const [paused, setPaused] = useState<string[]>([]);
  const [notes, setNotes] = useState<Record<string, string>>({});
  const [session, selectSession] = useState<Session>(() => startSelection());
  const [removedDraft, restoreDraft] = useState<Work | null>(null);
  const [removedNote, restoreNote] = useState<{
    id: string;
    text: string;
  } | null>(null);
  const [lastReview, markReview] = useState<Date | null>(null);
  const [savedLocal, setLocal] = useState(emptyLocal);
  const expandReferences = savedLocal.preferences?.expand_references ?? true;
  function showLocal(v: LocalState) {
    setLocal(v);
    const p = v.preferences;
    setPrefs(p ? { ...p, invite: p.frequency !== "off" } : defaults);
    markReview(
      p?.last_review_day ? new Date(p.last_review_day + "T12:00:00") : null,
    );
    setPaused([
      ...Object.keys(v.moments).filter((k) => v.moments[k].skipped),
      ...Object.keys(v.views).filter((k) => v.views[k].paused),
    ]);
    setNotes(
      Object.fromEntries(
        Object.entries(v.views).flatMap(([k, r]) =>
          r.reminder ? [[k, r.reminder]] : [],
        ),
      ),
    );
  }
  function changeLocal(change: LocalChange, done?: () => void) {
    if (!canWrite || active.current.key !== key || locked.current) return;
    void act(async () => {
      flow.beginNewIntent();
      let ok = false;
      try {
        const r = await flow.save({ kind: "local", change });
        ok = r.state === "committed_current";
        if (!ok && r.state !== "not_applied") setUnknown(true);
      } catch {
        if (flow.business.state === "unknown") setUnknown(true);
      }
      try {
        const local = await store.local!();
        const operations = await store.operations();
        showLocal(local);
        setOps(operations);
        restoreNote(null);
        if (ok) {
          if (active.current.key === key) done?.();
        } else {
          say(
            flow.business.state === "idle"
              ? "資料已變更，請核對後再操作。"
              : "結果待核對，請到設定查看保存結果。",
          );
          if (active.current.key === key) receipts();
        }
      } catch {
        setReady(false);
        setFailure(storageFailureCode("core_read_failed"));
      }
    });
  }
  function updateView(
    id: string,
    paused: boolean,
    reminder: string | null,
    done?: () => void,
  ) {
    const target = data.thoughts.find((t) => t.id === id);
    if (target)
      changeLocal(
        {
          kind: "set_view_flags",
          id,
          expected: target.revision,
          generation: savedLocal.views[id]?.generation ?? 0,
          paused,
          reminder,
        },
        done,
      );
  }
  function review(root?: Item, linked?: Understanding) {
    if (canWrite && savedLocal.preferences?.last_review_day !== day(new Date()))
      changeLocal(toSettings(prefs, savedLocal.preferences, day(new Date())));
    if (!session.picks.length) {
      const selection = startSelection(root);
      if (linked)
        selection.picks.push({ ref: identity(linked), owners: ["manual"] });
      selectSession(selection);
    } else if (root) say("先接續剛才的選擇，沒有自動加入其他內容。");
    go({ page: "comparison" });
  }
  const [unknown, setUnknown] = useState(false);
  const [discarding, setDiscarding] = useState<{
    item: Work;
    page: number;
  } | null>(null);
  const pendingDiscard = useRef<typeof discarding>(null);
  function cancelDiscard() {
    pendingDiscard.current = null;
    setDiscarding(null);
  }
  const [expanded, expand] = useState(false);
  const work =
    route.page === "edit" ? drafts.find((w) => w.id === route.id) : undefined;
  const writeBlocked = ops.some((o) =>
    ["unknown", "in_progress"].includes(o.view.state),
  );
  const canWrite =
    ready && !busy && !unknown && !writeBlocked && ops.length < 64;
  const home = () => go({ page: "home" });
  const receipts = () => go({ page: "operations" });
  const read = (m: Moment) => go({ page: "moment", id: m.id });
  const think = (u: Understanding) => go({ page: "understanding", id: u.id });
  useEffect(() => {
    document.documentElement.lang = "zh-Hant";
    let live = true;
    (async () => {
      const readyState = await store.ready();
      if (full) {
        const expected = readyState as typeof readyState & {
          schema_version?: number;
          application_id?: string;
        };
        if (
          expected.application_id !== "com.lifeos.review.v15.core" ||
          expected.schema_version !== 15004 ||
          expected.synthetic_only !== true ||
          !store.local
        )
          throw Error("core_identity");
        const initial = await store.local();
        if (live) showLocal(initial);
      }
      if (!live) return;
      const operations = await store.operations(),
        entries = await library(store);
      if (live) {
        setData(entries);
        setOps(operations);
        setReady(true);
      }
    })().catch((err) => {
      if (live) setFailure(storageFailureCode(err));
    });
    return () => {
      live = false;
    };
  }, [store]);
  useEffect(() => {
    cancelDiscard();
    if (preview && route.page !== "delete" && !locked.current) {
      setPreview(null);
      void flow
        .cancel(preview)
        .catch(() => say("取消狀態待確認，不會重新送出。"));
    }
  }, [key, preview, route.page, flow]);
  async function reload() {
    restoreDraft(null);
    restoreNote(null);
    // Drop every old projection before reading again. A failed read must not expose stale text.
    setData(empty);
    setOps([]);
    refresh((n) => n + 1);
    try {
      const operations = await store.operations();
      const entries = await library(store);
      setOps(operations);
      setData(entries);
      if (full) {
        showLocal(await store.local!());
        return;
      }
      const liveIds = new Set(
        [...entries.moments, ...entries.thoughts].map((x) => x.id),
      );
      setPaused((prev) => prev.filter((id) => liveIds.has(id)));
      setNotes((prev) =>
        Object.fromEntries(
          Object.entries(prev).filter(([id]) => liveIds.has(id)),
        ),
      );
    } catch (error) {
      setReady(false);
      setFailure(storageFailureCode(error));
      throw error;
    }
  }
  async function act(task: () => Promise<void>) {
    if (locked.current) return;
    cancelDiscard();
    locked.current = true;
    setBusy(true);
    say("");
    try {
      await task();
    } catch {
      say("目前未能核對結果。請保留資料，查看保存結果，不要重送。");
    } finally {
      locked.current = false;
      setBusy(false);
    }
  }
  function start(draft: Draft, picking = false) {
    if (!canWrite) return;
    say("");
    flow.beginNewIntent();
    const id = String(++next.current);
    setDrafts((prev) => [
      {
        id,
        draft,
        picking,
        reviewed: atStart(draft, data),
        filter: { ...clean, visibility: "active" },
      },
      ...prev,
    ]);
    go({ page: "edit", id });
  }
  function update(w: Work) {
    if (
      locked.current ||
      !work ||
      w.id !== work.id ||
      w.uncertain ||
      work.uncertain ||
      active.current.key !== key
    )
      return;
    cancelDiscard();
    setDrafts((prev) =>
      prev.includes(work) ? [w, ...prev.filter((d) => d.id !== w.id)] : prev,
    );
  }
  function forget(id: string) {
    setDrafts((prev) => prev.filter((w) => w.id !== id));
  }
  function askDiscard(item: Work) {
    if (locked.current || active.current.key !== key || !drafts.includes(item))
      return;
    // Work is replaced on every edit. The original entry can only ask, never confirm.
    const question = { item, page: key };
    pendingDiscard.current = question;
    setDiscarding(question);
  }
  function confirmDiscard(question: NonNullable<typeof discarding>) {
    if (
      locked.current ||
      pendingDiscard.current !== question ||
      active.current.key !== question.page
    )
      return;
    cancelDiscard();
    const item = question.item;
    if (!drafts.includes(item)) return;
    if (full) restoreDraft(item.uncertain ? null : item);
    setDrafts((prev) => prev.filter((w) => w !== item));
    if (route.page === "edit") home();
    say(
      item.uncertain
        ? "已移除核對副本，原操作結果不變。"
        : "已放棄草稿，已存內容不受影響。",
    );
  }
  function saveDraft(item: Work) {
    const d = item.draft;
    if (
      !canWrite ||
      active.current.key !== key ||
      item !== work ||
      item.uncertain ||
      item.picking ||
      !valid(d) ||
      unchanged(d) ||
      !current(d, data) ||
      changes(d, data, item.reviewed).length
    )
      return;
    void act(async () => {
      const r = request(d);
      if (r.kind !== "u_revise") return commit(r);
      // Bind the native preview BEFORE the final read. Tx E still rejects anything
      // changing after this handle was made. Never submit an unreviewed snapshot.
      let edit: Prepared;
      try {
        edit = await flow.prepare(r);
      } catch {
        await reload();
        say("未能開始修訂，請核對理解與出處。");
        return;
      }
      let proceed = false;
      try {
        const fresh = await library(store);
        setData(fresh);
        proceed =
          active.current.key === key &&
          current(d, fresh) &&
          changes(d, fresh, item.reviewed).length === 0;
      } finally {
        if (!proceed) await flow.cancel(edit);
      }
      if (proceed) await commit(r, edit);
    });
  }
  function deletion(r: Request & { id: string }) {
    if (drafts.some((w) => depends(w.draft, r.id))) {
      say("有草稿用到這份內容，請先回到今天接續或放棄那份草稿。");
      return;
    }
    void act(async () => {
      const edit = await flow.prepare(r);
      if (active.current.key !== key) {
        await flow.cancel(edit);
        return;
      }
      setPreview(edit);
      go({ page: "delete" });
    });
  }
  async function commit(r: Request, edit?: Prepared) {
    const deleting = r.kind === "moment_delete" || r.kind === "u_delete";
    // Capture the submitted, normalized values together with the exact original
    // targets and source ordinals. Unknown copies cannot become new intents.
    const copy =
      work &&
      snapshot({
        ...work,
        uncertain: true,
        draft:
          work.draft.kind === "understanding" && "title" in r
            ? { ...work.draft, title: r.title ?? "" }
            : work.draft,
      });
    function retainCopy() {
      if (copy)
        setDrafts((prev) => prev.map((w) => (w.id === copy.id ? copy : w)));
    }
    let result;
    try {
      result = edit ? await flow.confirm(edit) : await flow.save(r);
    } catch (error) {
      const stale = String(error).includes("stale");
      if (flow.business.state === "unknown") {
        setUnknown(true);
        retainCopy();
      }
      await reload();
      say(
        stale
          ? "內容或影響範圍變了。請重新查看，再決定是否提交。"
          : flow.business.state === "idle"
            ? "未能開始保存，請檢查內容及出處。"
            : "回覆未能核對，請查看保存結果。",
      );
      if (active.current.key === key && deleting)
        go({ page: "operations" }, true);
      return;
    } finally {
      if (deleting) setPreview(null);
    }
    if (result.state === "not_applied") {
      say("這次沒有保存。請先核對內容，若仍要刪除，請重新查看影響範圍並確認。");
      await reload();
      if (deleting && active.current.key === key)
        go(
          {
            page: r.kind === "u_delete" ? "understanding" : "moment",
            id: r.id,
          },
          true,
        );
      return;
    }
    const committed = result.state.startsWith("committed_");
    if (work) {
      if (committed) forget(work.id);
      else retainCopy();
    }
    if (!committed) setUnknown(true);
    if (deleting) {
      setMf(clean);
      setUf(clean);
    }
    await reload();
    say(
      result.state === "committed_current"
        ? r.kind.startsWith("u_")
          ? "這份理解已留下。"
          : "這個片刻已留下。"
        : labels[result.state],
    );
    if (active.current.key !== key) return;
    if (committed && result.result_id)
      go(
        {
          page: r.kind.startsWith("u_") ? "understanding" : "moment",
          id: result.result_id,
        },
        true,
      );
    else if (committed && deleting)
      go({ page: r.kind === "u_delete" ? "understandings" : "moments" }, true);
    else go({ page: "operations" }, true);
  }
  function pause(id: string, u = false) {
    const off = paused.includes(id);
    return (
      <button
        onClick={() => {
          if (full) {
            const remove = () => {
              if (!off)
                selectSession((prev) => ({
                  ...prev,
                  reading: false,
                  picks: withdraw(
                    prev.picks,
                    prev.picks.filter((p) => p.ref.id === id).map((p) => p.ref),
                  ),
                }));
            };
            if (u) updateView(id, !off, notes[id] ?? null, remove);
            else {
              const item = data.moments.find((m) => m.id === id);
              if (item)
                changeLocal(
                  {
                    kind: "set_moment_flags",
                    id,
                    expected: item.revision,
                    generation: savedLocal.moments[id]?.generation ?? 0,
                    skipped: !off,
                  },
                  remove,
                );
            }
            return;
          }
          setPaused((prev) =>
            off ? prev.filter((v) => v !== id) : [...prev, id],
          );
        }}
      >
        {off ? "恢復列入回看" : u ? "先放一放" : "回看時先略過"}
      </button>
    );
  }
  function momentActions(m: Moment, linked?: Understanding) {
    return (
      <>
        {linked && (
          <section className="panel">
            <small>後來發生的事 · 連到</small>
            <h2>{displayTitle(linked)}</h2>
            <p>原來的理解與出處沒有改動。</p>
            {full && (
              <button
                disabled={paused.includes(m.id) || paused.includes(linked.id)}
                onClick={() => review(m, linked)}
              >
                接著這份理解，一起看看
              </button>
            )}
            <button className="primary" onClick={() => think(linked)}>
              回到原理解
            </button>
            <button disabled={!canWrite} onClick={() => start(writing(linked))}>
              調整這份理解
            </button>
            <button
              onClick={() => {
                say("已維持原樣，沒有建立新版本。");
                think(linked);
              }}
            >
              先維持原樣
            </button>
          </section>
        )}
        {full && (
          <>
            <TermEditor
              key={"terms-" + m.revision}
              id={m.id}
              revision={m.revision}
              enabled={canWrite}
              save={changeLocal}
            />
            <Companion
              expandReferences={expandReferences}
              key={m.revision}
              moment={m}
              enabled={canWrite}
              refresh={async () => setOps(await store.operations())}
              retained={async () => {
                await reload();
                say("已留下理解，可在我的理解查看。");
              }}
              ownDraft={(title, body) =>
                start({
                  kind: "understanding",
                  title,
                  body,
                  sources: [
                    {
                      action: "add",
                      source: m.id,
                      revision: m.revision,
                      role: "start",
                    },
                  ],
                })
              }
            />
          </>
        )}
        <button
          className={linked ? "wide" : "primary"}
          disabled={!canWrite}
          onClick={() =>
            start({
              ...writing(),
              sources: [
                {
                  action: "add",
                  source: m.id,
                  revision: m.revision,
                  role: "start",
                },
              ],
            })
          }
        >
          寫下我的理解
        </button>
        <button className="link" onClick={home}>
          先到這裡
        </button>
        <details className="fold">
          <summary>
            管理這個片刻{paused.includes(m.id) ? " · 回看時略過" : ""}
          </summary>
          <button
            disabled={!canWrite}
            onClick={() =>
              start({
                kind: "moment",
                target: m,
                content: m.content,
                name: m.name ?? undefined,
              })
            }
          >
            更正片刻
          </button>
          {pause(m.id)}
          <button
            className="danger"
            disabled={!canWrite}
            onClick={() =>
              deletion({
                kind: "moment_delete",
                id: m.id,
                expected: m.revision,
              })
            }
          >
            刪除片刻…
          </button>
        </details>
      </>
    );
  }
  function thoughtActions(u: Understanding) {
    return (
      <>
        {full && (
          <button
            className="wide"
            disabled={paused.includes(u.id)}
            onClick={() => review(u)}
          >
            帶著這份理解回看
          </button>
        )}
        {full && !notes[u.id] && removedNote?.id === u.id && (
          <button
            onClick={() => {
              updateView(u.id, paused.includes(u.id), removedNote.text);
            }}
          >
            復原小提醒
          </button>
        )}
        {notes[u.id] && (
          <section className="panel">
            <small>我的小提醒{!full && " · 本次開啟"}</small>
            <p className="prose">{notes[u.id]}</p>
          </section>
        )}
        <button
          className="primary"
          disabled={!canWrite}
          onClick={() => start({ kind: "moment", linked: u, content: "" })}
        >
          記下後來發生的事
        </button>
        <button
          className="wide"
          disabled={!canWrite}
          onClick={() => start(writing(u))}
        >
          調整這份理解
        </button>
        <button
          className="link"
          onClick={() => go({ page: "reminder", id: u.id })}
        >
          {notes[u.id] ? "修改小提醒" : "給自己留個小提醒"}
        </button>
        <details className="fold">
          <summary>
            管理這份理解{paused.includes(u.id) ? " · 先放一放" : ""}
          </summary>
          {pause(u.id, true)}
          <button
            className="danger"
            disabled={!canWrite}
            onClick={() =>
              deletion({ kind: "u_delete", id: u.id, expected: u.revision })
            }
          >
            刪除這份理解…
          </button>
        </details>
      </>
    );
  }
  // Render directly after the requesting control. A second tap at the
  // same coordinates must never land on a newly overlaid confirmation.
  const confirmation = (item: Work) =>
    discarding &&
    discarding.page === key &&
    item === discarding.item &&
    !busy && (
      <section className="panel confirm" role="alert">
        {discarding.item.uncertain
          ? "移除這份核對副本？不會取消、重送或結案。"
          : "放棄這份未保存的草稿？已存內容不會刪除。"}
        <small>
          {description(discarding.item)} ·{" "}
          {excerpt(
            discarding.item.draft.kind === "moment"
              ? discarding.item.draft.content
              : discarding.item.draft.body,
            32,
          )}
        </small>
        <button onClick={cancelDiscard}>先保留</button>
        <button
          disabled={busy}
          className="danger"
          onClick={() => confirmDiscard(discarding)}
        >
          {discarding.item.uncertain ? "確認移除副本" : "確認放棄"}
        </button>
      </section>
    );
  const range = recent(prefs.days);
  const invitation =
    prefs.invite &&
    (!full || due(prefs.frequency, lastReview)) &&
    data.moments.some((m) => matches(m, range, paused.includes(m.id)));
  const index = nav.some(([page]) => page === route.page);
  const waiting =
    busy && (flow.business.state === "saving" || !!work || !!preview);
  return (
    <div
      className="a-shell"
      onClickCapture={() => {
        if (notice) say("");
      }}
      data-tone={prefs.tone}
      data-font={prefs.font}
    >
      <header>
        {route.page !== "home" && (
          <button className="link" aria-label="上一頁" onClick={back}>
            ‹ 返回
          </button>
        )}
        <button
          className="brand"
          disabled={!ready || busy}
          onClick={() => {
            say("");
            home();
          }}
        >
          Life OS
        </button>
        {work ? (
          <button className="link" disabled={busy} onClick={home}>
            先到這裡
          </button>
        ) : (
          <button
            className="gear"
            disabled={!ready || busy}
            aria-label="設定"
            onClick={() => go({ page: "settings" })}
          >
            ⚙︎
          </button>
        )}
      </header>
      {!ready && (
        <p role="status">
          {failure
            ? "無法開啟儲存，操作已暫停。代碼：" +
              failure +
              "。請保留畫面，不要清除 App 資料。"
            : "正在核對儲存…"}
        </p>
      )}
      {ready && (
        <>
          {notice && (
            <div className="notice" role="status">
              {notice}
              <button
                className="link"
                aria-label="關閉提示"
                onClick={() => say("")}
              >
                ×
              </button>
            </div>
          )}
          {waiting && <p role="status">保存中，離開畫面不代表取消。</p>}
          {(unknown || writeBlocked || ops.length >= 64) && (
            <section role="alert">
              {unknown || writeBlocked
                ? "保存結果待確認。請核對已存內容，不要重送這份草稿。"
                : "已有 64 筆待確認的操作。請先核對並完成其中一筆。"}
              {route.page !== "operations" && (
                <button onClick={receipts} disabled={busy}>
                  確認保存結果
                </button>
              )}
              {unknown && !writeBlocked && route.page === "operations" && (
                <button
                  disabled={busy}
                  onClick={() => {
                    flow.beginNewIntent();
                    setUnknown(false);
                    say("先前的結果仍須核對，沒有重新送出。");
                    home();
                  }}
                >
                  我已檢查已存內容，另開新操作
                </button>
              )}
            </section>
          )}
          {flow.priorUnknown && (
            <small>先前的保存結果仍須依已存內容核對。</small>
          )}
        </>
      )}
      <main key={key} tabIndex={-1}>
        {ready && full && removedDraft && canWrite && (
          <button
            className="link"
            onClick={() => {
              if (locked.current || active.current.key !== key) return;
              cancelDiscard();
              setDrafts((prev) =>
                prev.some((w) => w.id === removedDraft.id)
                  ? prev
                  : [removedDraft, ...prev],
              );
              restoreDraft(null);
              say("已復原剛才放棄的草稿。");
            }}
          >
            復原放棄草稿
          </button>
        )}
        {ready && full && route.page === "comparison" && (
          <Review
            canWrite={canWrite}
            data={data}
            paused={paused}
            session={session}
            update={selectSession}
            close={home}
            open={(r) => ("body" in r ? think(r) : read(r))}
            write={(moments, target) => {
              if (
                locked.current ||
                active.current.key !== key ||
                !canWrite ||
                moments.some((r) => !exact(data, r))
              )
                return;
              const d = writing(target);
              for (const m of moments) {
                const old = target?.refs.find((r) => r.source === m.id);
                if (old && old.revision !== m.revision) {
                  say("原理解引用較早的版本，請先在原理解核對出處。");
                  return;
                }
                if (!old)
                  d.sources.push({
                    action: "add",
                    source: m.id,
                    revision: m.revision,
                    role: target || d.sources.length ? "later" : "start",
                  });
              }
              if (d.sources.length > 32) {
                say("含原有出處超過 32 筆，請調整選擇。");
                return;
              }
              start(d);
            }}
          />
        )}

        {ready && route.page === "home" && (
          <>
            <div className="hero">
              <small>今天 · 離線練習，僅限虛構內容</small>
              <h1>
                有什麼片刻，
                <br />
                你想留下來？
              </h1>
              <button
                className="primary"
                disabled={!canWrite}
                onClick={() => start({ kind: "moment", content: "" })}
              >
                寫下片刻
              </button>
            </div>
            {full && session.picks.length > 0 && (
              <section className="panel">
                <button onClick={() => review()}>接續上次選好的內容</button>
                <button
                  className="link"
                  onClick={() => selectSession(startSelection())}
                >
                  清除選擇
                </button>
              </section>
            )}
            {!!drafts.length && (
              <section>
                <h2>從上次繼續</h2>
                {drafts.slice(0, expanded ? drafts.length : 2).map((w) => (
                  <React.Fragment key={w.id}>
                    <div className="entry">
                      <button
                        className="row"
                        disabled={busy}
                        onClick={() => go({ page: "edit", id: w.id })}
                      >
                        <span>
                          <strong>
                            {w.uncertain ? "結果待確認 · " : ""}
                            {description(w)}
                          </strong>
                          <small>
                            {excerpt(
                              w.draft.kind === "moment"
                                ? w.draft.content
                                : w.draft.body,
                              32,
                            ) || "未保存的草稿"}
                          </small>
                        </span>
                        <b>›</b>
                      </button>
                      <button
                        className="link"
                        disabled={busy}
                        aria-label={
                          (w.uncertain ? "移除核對副本 " : "放棄草稿 ") +
                          description(w)
                        }
                        onClick={() => askDiscard(w)}
                      >
                        ×
                      </button>
                    </div>
                    {confirmation(w)}
                  </React.Fragment>
                ))}
                {drafts.length > 2 && (
                  <button
                    className="link"
                    onClick={() => {
                      cancelDiscard();
                      expand(!expanded);
                    }}
                  >
                    {expanded
                      ? "收起草稿"
                      : "全部草稿（" + drafts.length + "）"}
                  </button>
                )}
                <small>只在本次開啟期間保留。</small>
              </section>
            )}
            {invitation && (
              <section className="panel">
                <h2>要回看這段時間嗎？</h2>
                <small>
                  最近 {prefs.days} 天 ·{" "}
                  {full
                    ? new Intl.DateTimeFormat(prefs.locale, {
                        dateStyle: "medium",
                      }).format(new Date(range.from + "T12:00:00"))
                    : range.from}{" "}
                  至{" "}
                  {full
                    ? new Intl.DateTimeFormat(prefs.locale, {
                        dateStyle: "medium",
                      }).format(new Date(range.to + "T12:00:00"))
                    : range.to}
                </small>
                <button
                  className="wide"
                  onClick={() => {
                    if (full && canWrite)
                      changeLocal(
                        toSettings(
                          prefs,
                          savedLocal.preferences,
                          day(new Date()),
                        ),
                      );
                    setMf(range);
                    go({ page: "moments" });
                  }}
                >
                  看看這些片刻
                </button>
              </section>
            )}
            <section>
              <h2>最近留下的</h2>
              {data.moments.slice(0, 3).map((m) => (
                <Row
                  key={m.id}
                  item={m}
                  open={() => read(m)}
                  paused={paused.includes(m.id)}
                />
              ))}
              {!data.moments.length && (
                <p>還沒有片刻。寫幾個字就可以，想回來時，這裡會留著。</p>
              )}
              <button
                className="link"
                onClick={() => {
                  setMf(clean);
                  go({ page: "moments" });
                }}
              >
                查看全部片刻 →
              </button>
            </section>
            {(!full || writeBlocked || unknown || ops.length >= 64) && (
              <button className="link secondary" onClick={receipts}>
                確認保存結果{ops.length ? "（" + ops.length + "）" : ""}
              </button>
            )}
          </>
        )}
        {ready && route.page === "moments" && (
          <>
            <h1>回看片刻</h1>
            {full && (
              <button className="primary" onClick={() => review()}>
                選片刻與理解，一起回看
              </button>
            )}
            {data.moments.length > 0 && (
              <button
                className={full ? "link" : "primary"}
                disabled={!canWrite}
                onClick={() => start(writing(), true)}
              >
                選幾個片刻，一起閱讀
              </button>
            )}
            <Directory
              rows={data.moments}
              paused={paused}
              filter={mf}
              change={setMf}
              open={read}
            />
          </>
        )}
        {ready && route.page === "understandings" && (
          <>
            <h1>我的理解</h1>
            <Directory
              rows={data.thoughts}
              thoughts
              paused={paused}
              filter={uf}
              change={setUf}
              open={think}
            />
          </>
        )}
        {ready && route.page === "moment" && (
          <MomentReader
            key={generation}
            {...{ store, data, route, open: go, actions: momentActions }}
          />
        )}
        {ready && route.page === "understanding" && (
          <ThoughtReader
            key={generation}
            {...{ store, data, route, open: go, actions: thoughtActions }}
          />
        )}
        {ready && work && (
          <Editor
            {...{
              work,
              store,
              inspect: go,
              data,
              update,
              canWrite,
              busy,
              paused,
              open: read,
            }}
            save={() => saveDraft(work)}
            discard={() => askDiscard(work)}
            confirmation={confirmation(work)}
          />
        )}
        {ready && route.page === "delete" && preview && (
          <Removal
            full={full}
            edit={preview}
            busy={busy}
            confirm={() => void act(() => commit(preview.request, preview))}
            back={back}
          />
        )}
        {ready &&
          !busy &&
          ((route.page === "edit" && !work) ||
            (route.page === "delete" && !preview)) && (
            <button onClick={home}>這次操作已結束，回到今天</button>
          )}
        {ready && route.page === "operations" && (
          <Results
            {...{ flow, busy, operations: ops }}
            open={(o) =>
              o.view.result_id &&
              go({
                page: o.kind.startsWith("u_") ? "understanding" : "moment",
                id: o.view.result_id,
                revision: o.view.revision,
              })
            }
            run={(f) =>
              void act(async () => {
                await f();
                setOps(await store.operations());
              })
            }
          />
        )}
        {ready &&
          full &&
          (route.page === "settings" ||
            route.page === "appearance" ||
            route.page === "schedule" ||
            route.page === "language") && (
            <Settings
              expandReferences={expandReferences}
              enabled={canWrite}
              setExpandReferences={(value) =>
                changeLocal(
                  toSettings(prefs, savedLocal.preferences, undefined, value),
                )
              }
              page={route.page}
              value={prefs}
              apply={(p) =>
                changeLocal(toSettings(p, savedLocal.preferences), back)
              }
              open={(page) => go({ page })}
              back={back}
              receipts={receipts}
            />
          )}
        {ready && !full && route.page === "settings" && (
          <Preferences
            value={prefs}
            apply={(p) => {
              setPrefs(p);
              back();
            }}
            back={back}
            receipts={receipts}
          />
        )}
        {ready &&
          route.page === "reminder" &&
          data.thoughts.some((u) => u.id === route.id) && (
            <Reminder
              value={notes[route.id]}
              back={back}
              commit={(s) => {
                if (full) {
                  updateView(
                    route.id,
                    paused.includes(route.id),
                    s || null,
                    () => {
                      if (!s && notes[route.id])
                        restoreNote({ id: route.id, text: notes[route.id] });
                      back();
                    },
                  );
                  return;
                }
                setNotes({ ...notes, [route.id]: s });
                back();
              }}
            />
          )}
      </main>
      {index && (
        <nav aria-label="主要導覽">
          {nav.map(([page, label]) => (
            <button
              key={page}
              aria-current={route.page === page ? "page" : undefined}
              disabled={!ready || busy}
              onClick={() => route.page !== page && go({ page })}
            >
              {label}
            </button>
          ))}
        </nav>
      )}
    </div>
  );
}
