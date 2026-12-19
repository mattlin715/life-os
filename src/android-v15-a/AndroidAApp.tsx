import React, { useEffect, useMemo, useRef, useState } from "react";
import { client, type AClient, type Moment, type Operation, type Receipt, type Ref, type Request, type SourceChoice, type Understanding } from "./client";
import { AFlow, terminal, type Prepared } from "./flow";
import { type Draft, request, valid, moveSource } from "./draft";
import { displayTitle, storageFailureCode } from "./view";
import { rootHistory, pushHistory } from "./navigation";
import "./android-a.css";

type Route = { page: "home" | "moments" | "understandings" | "edit" | "delete" | "operations" } | { page: "moment" | "understanding"; id: string; revision?: string | null };
const date = (s: string) => new Date(s).toLocaleString("zh-TW", { hour12: false });
const labels: Record<Receipt["state"], string> = {
  in_progress: "仍在處理", unknown: "保存結果待確認", not_applied: "這次沒有保存", committed_current: "已讀回保存結果",
  committed_superseded: "已保存，之後已有新版", committed_not_current: "已保存，之後已有新版", committed_result_removed: "曾保存的內容已移除", committed_deleted: "已完成刪除", not_found: "查無此操作紀錄；不能據此判定未保存",
};
export function AndroidAApp({ store = client }: { store?: AClient }) {
  const flow = useMemo(() => new AFlow(store), [store]);
  const [, tick] = useState(0);
  const [route, setRoute] = useState<Route>({ page: "home" });
  const [ready, setReady] = useState(false);
  const [blocked, setBlocked] = useState(false);
  const [busy, setBusy] = useState(false);
  const busyRef = useRef(false);
  const epoch = useRef(0);
  const [notice, setNotice] = useState("");
  const [moments, setMoments] = useState<Moment[]>([]);
  const [momentCursor, setMomentCursor] = useState<string | null>(null);
  const [understandings, setUnderstandings] = useState<Understanding[]>([]);
  const [uCursor, setUCursor] = useState<string | null>(null);
  const [operations, setOperations] = useState<Operation[]>([]);
  const [moment, setMoment] = useState<Moment | null>(null);
  const [understanding, setUnderstanding] = useState<Understanding | null>(null);
  const [related, setRelated] = useState<Understanding[]>([]);
  const [draft, setDraft] = useState<Draft | null>(null);
  const [prepared, setPrepared] = useState<Prepared | null>(null);
  const [closureViews, setClosureViews] = useState<Record<string, Receipt>>({});
  const go = (next: Route, push = true) => { ++epoch.current; setBlocked(true); setMoment(null); setUnderstanding(null); setRelated([]); if (push) window.history.pushState(pushHistory(next, window.history.state), ""); setRoute(next); };
  useEffect(() => flow.subscribe(() => tick(n => n + 1)), [flow]);
  useEffect(() => {
    let live = true;
    window.history.replaceState(rootHistory({ page: "home" }), "");
    store.ready().then(() => { if (live) setReady(true); }).catch(error => { if (live) { setBlocked(true); setNotice(`無法開啟儲存，操作已暫停。代碼：${storageFailureCode(error)}。請保留畫面供檢查，不要清除 App 資料。`); } });
    return () => { live = false; ++epoch.current; };
  }, [store]);
  useEffect(() => {
    const back = () => {
      if (busyRef.current) { ++epoch.current; setNotice("已送出的保存仍可能完成；請回到確認保存結果，不會自動重送。"); }
      if (prepared && !busyRef.current) void flow.cancel(prepared).catch(() => setNotice("放棄狀態尚未確認；不會重新送出。")).finally(() => setPrepared(null));
      go((window.history.state as Route | null) ?? { page: "home" }, false);
    };
    window.addEventListener("popstate", back); return () => window.removeEventListener("popstate", back);
  }, [prepared, flow]);
  const reload = async (token = epoch.current) => {
    const [m, u, ops] = await Promise.all([store.moments(), store.understandings(), store.operations()]);
    const details = await Promise.all(u.ids.map(id => store.understanding(id)));
    if (token !== epoch.current) return;
    setMoments(m.items); setMomentCursor(m.cursor); setUnderstandings(details); setUCursor(u.cursor); setOperations(ops); setBlocked(false);
  };
  useEffect(() => {
    if (!ready) return;
    const token = ++epoch.current;
    void (async () => {
      await reload(token);
      if (route.page === "moment") {
        const m = await store.moment(route.id, route.revision);
        const ids = await store.byMoment(route.id);
        const us = await Promise.all(ids.map(id => store.understanding(id)));
        if (token === epoch.current) { setMoment(m); setRelated(us); }
      }
      if (route.page === "understanding") {
        const u = await store.understanding(route.id, route.revision);
        if (token === epoch.current) setUnderstanding(u);
      }
    })().catch(() => { if (token === epoch.current) { setBlocked(true); setMoment(null); setUnderstanding(null); setRelated([]); setMoments([]); setUnderstandings([]); setOperations([]); setMomentCursor(null); setUCursor(null); setNotice("目前讀回未能核對。資料已保留，請勿重送或清除資料。"); } });
  }, [ready, route]);
  const act = async (work: () => Promise<void>) => {
    if (busyRef.current) return;
    busyRef.current = true; setBusy(true);
    try { await work(); }
    catch {
      setNotice("這次操作的回覆未能核對；保存與結案結果請分別查看，不會自動重送。");
      try { setOperations(await store.operations()); } catch { setBlocked(true); }
    }
    finally { busyRef.current = false; setBusy(false); }
  };
  const beginDraft = (d: Draft) => {
    if (draft) { setNotice("已有未保存的草稿；請先繼續或明確放棄。"); go({ page: "edit" }); return; }
    setDraft(d); go({ page: "edit" });
  };
  const finish = async (r: Receipt, kind: Request["kind"]) => {
    if (!r.state.startsWith("committed_")) { setNotice(labels[r.state]); go({ page: "operations" }); return; }
    setDraft(null); setPrepared(null); setMoment(null); setUnderstanding(null); setRelated([]); setMoments([]); setUnderstandings([]); setOperations([]); setMomentCursor(null); setUCursor(null); setBlocked(true);
    setNotice(labels[r.state]);
    if (r.result_id) go({ page: kind === "u_create" || kind === "u_revise" ? "understanding" : "moment", id: r.result_id, revision: r.revision });
    else go({ page: kind === "u_delete" ? "understandings" : "moments" });
  };
  const deletePreview = (r: Request) => void act(async () => {
    if (draft) { setNotice("請先處理未保存的草稿，再開始刪除。"); return; }
    setPrepared(await flow.prepare(r)); go({ page: "delete" });
  });
  const sourceText = (ref: Ref) => ref.state === "removed" ? "這個片刻已移除" : "當時引用的片刻版本";
  const openResult = (r: Receipt, kind: Request["kind"]) => { if (r.result_id) go({ page: kind === "u_create" || kind === "u_revise" ? "understanding" : "moment", id: r.result_id, revision: r.revision }); };
  const capacity = operations.length >= 64;
  const unsettled = operations.some(o => o.view.state === "unknown" || o.view.state === "in_progress");
  const canWrite = ready && !blocked && !busy && !capacity && !unsettled;
  const loadMore = (kind: "moment" | "understanding") => void act(async () => {
    const token = epoch.current;
    if (kind === "moment" && momentCursor) {
      const page = await store.moments(momentCursor); if (token !== epoch.current) return;
      setMoments(old => [...new Map([...old, ...page.items].map(m => [m.id, m])).values()]); setMomentCursor(page.cursor);
    } else if (kind === "understanding" && uCursor) {
      const page = await store.understandings(uCursor); const rows = await Promise.all(page.ids.map(id => store.understanding(id))); if (token !== epoch.current) return;
      setUnderstandings(old => [...new Map([...old, ...rows].map(u => [u.id, u])).values()]); setUCursor(page.cursor);
    }
  });
  return <div className="a-shell">
    <header className="a-header"><button onClick={() => go({ page: "home" })} disabled={busy || !ready}>Life OS</button><span>離線 · 合成資料練習版</span></header>
    <p className="a-boundary">只輸入虛構內容。這裡沒有 AI；已存內容可重開，未存草稿可能消失。</p>
    <nav aria-label="主要導覽">{([['home', '今天'], ['moments', '回看'], ['understandings', '我的理解']] as const).map(([page, label]) => <button key={page} aria-current={route.page === page ? "page" : undefined} disabled={busy || !ready} onClick={() => go({ page })}>{label}</button>)}</nav>
    {notice && <p role="status" className="a-notice">{notice}<button aria-label="關閉提示" onClick={() => setNotice("")}>×</button></p>}
    {flow.business.state === "saving" && <p role="status">保存中；離開畫面不代表取消。</p>}
    {flow.business.state === "unknown" && <p role="alert">保存結果待確認。請核對已存內容，不要重送這份草稿。<button onClick={() => go({ page: "operations" })}>確認保存結果</button><button disabled={busy || unsettled || blocked || capacity} onClick={() => { flow.beginNewIntent(); setNotice("已另開新操作；上次保存結果並未被判定為未保存，不會自動重送。"); }}>我已檢查已存內容，另開新操作</button></p>}
    {flow.business.state === "saved" && flow.business.result && <p role="status">保存結果：{labels[flow.business.result.state]}</p>}
    {flow.priorUnknown && <p>先前一次保存仍須依已存內容核對；新操作不代表它沒有保存。</p>}
    {capacity && <p role="alert">已有 64 筆待確認的操作。先核對並完成其中一筆，再新增內容。</p>}
    {!ready && !blocked && <p>正在核對儲存…</p>}
    {ready && route.page === "home" && <main><p className="a-eyebrow">留下片刻，也留下自己的理解</p><h1>今天，想記下什麼？</h1><button className="a-primary" disabled={!canWrite} onClick={() => beginDraft({ kind: "moment", content: "" })}>記下片刻</button>{draft && <section><h2>從上次繼續</h2><button onClick={() => go({ page: "edit" })}>繼續未保存的草稿</button></section>}<section><h2>最近留下的</h2>{moments.slice(0, 3).map(m => <button className="a-row" key={m.id} onClick={() => go({ page: "moment", id: m.id })}><time>{date(m.created_at)}</time><span>{m.content.slice(0, 100)}</span></button>)}</section><button onClick={() => go({ page: "operations" })}>確認保存結果{operations.length ? `（${operations.length}）` : ""}</button></main>}
    {ready && route.page === "moments" && <main><h1>回看片刻</h1>{moments.map(m => <button className="a-row" key={m.id} onClick={() => go({ page: "moment", id: m.id })}><time>{date(m.created_at)}</time><span>{m.content.slice(0, 160)}</span></button>)}{momentCursor && <button disabled={busy} onClick={() => loadMore("moment")}>載入更多片刻</button>}{!moments.length && <p>還沒有留下片刻。</p>}</main>}
    {ready && route.page === "understandings" && <main><h1>我的理解</h1>{understandings.map(u => <button className="a-row" key={u.id} onClick={() => go({ page: "understanding", id: u.id })}><strong>{displayTitle(u)}</strong><span>{u.title ? u.body.slice(0, 120) : Array.from(u.body.trimStart()).slice(36, 120).join("")}</span></button>)}{uCursor && <button disabled={busy} onClick={() => loadMore("understanding")}>載入更多理解</button>}{!understandings.length && <p>理解可以由你自己寫下，不需要先有 AI 回應。</p>}</main>}
    {route.page === "moment" && moment && <main><h1>記下的片刻</h1><time>{date(moment.created_at)}</time><p className="a-prose">{moment.content}</p>{moment.current_revision && moment.current_revision !== moment.revision ? <><p>這是當時的版本。</p><button onClick={() => go({ page: "moment", id: moment.id })}>查看目前片刻</button></> : <><button disabled={!canWrite} onClick={() => beginDraft({ kind: "moment", content: moment.content, target: moment })}>更正片刻</button><button disabled={!canWrite} onClick={() => beginDraft({ kind: "understanding", title: "", body: "", sources: [{ action: "add", source: moment.id, revision: moment.revision, role: "start" }] })}>寫下我的理解</button><button disabled={!canWrite} onClick={() => deletePreview({ kind: "moment_delete", id: moment.id, expected: moment.revision })}>刪除片刻…</button></>}<section><h2>這個片刻的理解</h2>{related.map(u => <button className="a-row" key={u.id} onClick={() => go({ page: "understanding", id: u.id })}>{displayTitle(u)}</button>)}{moment.links?.map(l => <button key={l.revision} onClick={() => go({ page: "understanding", id: l.understanding, revision: l.revision })}>回到新增片刻時的理解版本</button>)}</section></main>}
    {route.page === "understanding" && understanding && <main><p className="a-eyebrow">本人寫下 · 第 {understanding.seq} 版</p><h1>{displayTitle(understanding)}</h1><p className="a-prose">{understanding.body}</p>{route.revision && <button onClick={() => go({ page: "understanding", id: understanding.id })}>查看目前版本，才能編輯</button>}{!route.revision && <><button disabled={!canWrite} onClick={() => beginDraft({ kind: "understanding", target: understanding, title: understanding.title || "", body: understanding.body, sources: understanding.refs.map(r => ({ action: "keep", ordinal: r.ordinal })) })}>修訂我的理解</button><button disabled={!canWrite} onClick={() => beginDraft({ kind: "moment", content: "", linked: understanding })}>新增後來的片刻</button><button disabled={!canWrite} onClick={() => deletePreview({ kind: "u_delete", id: understanding.id, expected: understanding.revision })}>刪除這份理解…</button></>}<details><summary>這份理解的出處</summary>{understanding.refs.map(r => <div className="a-source" key={r.ordinal}><span>{r.role === "start" ? "起點 · " : ""}{sourceText(r)}</span>{r.state === "bound" && r.source && <button onClick={() => go({ page: "moment", id: r.source!, revision: r.revision })}>查看當時版本</button>}</div>)}<p>來源移除不會刪掉你自寫的文字或摘錄。</p></details></main>}
    {route.page === "edit" && draft && <main><fieldset className="a-draft-controls" disabled={busy}><p className="a-eyebrow">{draft.kind === "moment" ? "記下片刻" : "留下自己的理解"}</p><h1>{draft.kind === "moment" ? draft.linked ? "後來，發生了什麼？" : "想留下什麼？" : "我現在怎麼理解這件事？"}</h1>{draft.kind === "understanding" && <><label htmlFor="a-title">給這份理解一個名字（可留白）</label><p id="a-title-help">留白時，會用內容開頭作為標題。</p><input id="a-title" aria-describedby="a-title-help" autoComplete="off" value={draft.title} onChange={e => setDraft({ ...draft, title: e.target.value })} /></>}<label htmlFor="a-body">{draft.kind === "moment" ? "片刻內容" : "我的理解"}</label><textarea id="a-body" autoComplete="off" rows={8} value={draft.kind === "moment" ? draft.content : draft.body} onChange={e => setDraft(draft.kind === "moment" ? { ...draft, content: e.target.value } : { ...draft, body: e.target.value })} />{draft.kind === "moment" && draft.linked && <><p>會連回這份理解的當時版本，不改動理解或出處。</p><button onClick={() => setDraft({ kind: "moment", content: draft.content })}>改為單獨保存片刻</button></>}{draft.kind === "understanding" && <section><h2>與這份理解相關的片刻</h2><p>已選 {draft.sources.length}／32；已移除的保留出處也計入。</p><ol className="a-selected">{draft.sources.map((s, i) => {
      const ref = s.action === "keep" ? draft.target?.refs.find(r => r.ordinal === s.ordinal) : null;
      const source = s.action === "add" ? s.source : ref?.source;
      const revision = s.action === "add" ? s.revision : ref?.revision;
      return <li key={s.action === "keep" ? `keep-${s.ordinal}` : s.source}><span>{ref?.state === "removed" ? "這個片刻已移除" : "已選片刻的當時版本"}{(s.action === "add" ? s.role : ref?.role) === "start" ? " · 起點" : ""}</span>{source && <button onClick={() => go({ page: "moment", id: source, revision })}>查看當時版本</button>}<button aria-label={`上移第${i + 1}條出處`} disabled={i === 0} onClick={() => setDraft({ ...draft, sources: moveSource(draft.sources, i, i - 1) })}>↑</button><button aria-label={`下移第${i + 1}條出處`} disabled={i === draft.sources.length - 1} onClick={() => setDraft({ ...draft, sources: moveSource(draft.sources, i, i + 1) })}>↓</button></li>;
    })}</ol><p>新建需要一條起點；修訂可以沒有起點。取消起點不會自動提升其他出處。</p>{draft.target?.refs.map(r => <label className="a-choice" key={r.ordinal}><input type="checkbox" checked={draft.sources.some(s => s.action === "keep" && s.ordinal === r.ordinal)} onChange={e => setDraft({ ...draft, sources: e.target.checked ? [...draft.sources, { action: "keep", ordinal: r.ordinal }] : draft.sources.filter(s => s.action !== "keep" || s.ordinal !== r.ordinal) })} /><span>{sourceText(r)}{r.role === "start" ? " · 起點" : ""}</span></label>)}{moments.filter(m => !draft.target?.refs.some(r => r.state === "bound" && r.source === m.id && draft.sources.some(s => s.action === "keep" && s.ordinal === r.ordinal))).map(m => { const selected = draft.sources.find(s => s.action === "add" && s.source === m.id); return <div className="a-source" key={m.id}><label className="a-choice"><input type="checkbox" checked={!!selected} onChange={e => setDraft({ ...draft, sources: e.target.checked ? [...draft.sources, { action: "add", source: m.id, revision: m.revision, role: !draft.target && draft.sources.length === 0 ? "start" : "later" }] : draft.sources.filter(s => s.action !== "add" || s.source !== m.id) })} /><span>{m.content.slice(0, 100)}</span></label>{selected?.action === "add" && <label className="a-choice"><input type="radio" name="start-source" checked={selected.role === "start"} onChange={() => setDraft({ ...draft, sources: draft.sources.map(s => s.action === "add" ? { ...s, role: s.source === m.id ? "start" : "later" } : s) })} />以這個片刻為起點</label>}</div>; })}{momentCursor && <button disabled={busy} onClick={() => loadMore("moment")}>載入更多可選片刻</button>}<p>出處固定在選取時的版本，不會自動跟著來源更正。</p></section>}<button className="a-primary" disabled={!canWrite || !valid(draft) || flow.business.state === "unknown"} onClick={() => void act(async () => { const r = request(draft); await finish(await flow.save(r), r.kind); })}>保存</button><button disabled={busy} onClick={() => go({ page: "home" })}>先放著，回到今天</button><button disabled={busy} onClick={() => { setDraft(null); setNotice("已放下草稿；不會撤銷可能已送出或已保存的內容。"); go({ page: "home" }); }}>放下這份草稿</button></fieldset></main>}
    {route.page === "delete" && prepared && <main><h1>先確認刪除影響</h1><p>{prepared.request.kind === "u_delete" ? "將刪除這份本人理解的所有版本與關聯；原片刻會保留。" : "將刪除片刻內容並移除系統出處與導覽；你自寫的理解仍會保留。"}</p><p>{prepared.request.kind === "u_delete" ? `將刪除 ${prepared.impact?.revisions ?? 0} 個理解版本，並移除 ${prepared.impact?.source_references ?? 0} 筆出處與 ${prepared.impact?.followups ?? 0} 個導覽關聯。` : `將移除 ${prepared.impact?.source_references ?? 0} 筆出處指標與 ${prepared.impact?.followups ?? 0} 個導覽關聯；本人理解版本不會被刪除。`}</p><p>相關保存確認紀錄的結果識別也會一併清理。</p><p>不提供復原。內容已變動時，必須重新預覽。</p><button className="a-danger" disabled={!canWrite} onClick={() => void act(async () => { const edit = prepared; await finish(await flow.confirm(edit), edit.request.kind); })}>確認刪除</button><button disabled={busy} onClick={() => void act(async () => { await flow.cancel(prepared); setPrepared(null); go({ page: "home" }); })}>取消，不刪除</button></main>}
    {ready && route.page === "operations" && <main><h1>確認保存結果</h1><p>保存內容與完成這次確認是兩件事；確認不會重新送出內容。</p>{operations.map(o => <section className="a-operation" key={o.view.op_id}><time>{date(o.prepared_at)}</time><h2>{labels[o.view.state]}</h2>{o.view.result_id && <button disabled={busy} onClick={() => openResult(o.view, o.kind)}>查看已存內容</button>}{o.view.state === "unknown" && <button disabled={busy} onClick={() => void act(async () => { await store.resolve(o.view.op_id); await reload(); setNotice("已按原生契約核對；沒有重送內容。"); })}>核對這次保存</button>}{terminal(o.view) && <button disabled={busy} onClick={() => void act(async () => { setClosureViews(v => ({ ...v, [o.view.op_id]: o.view })); await flow.closeReceipt(o.view); await reload(); })}>我已核對，完成這次確認</button>}</section>)}{!operations.length && <p>目前沒有待確認的操作紀錄。查不到紀錄不代表內容沒有保存。</p>}{Object.entries(closureViews).map(([op]) => { const state = flow.closures.get(op); return state && <section className="a-operation" key={op}><p>{state === "closed" ? "這次確認已完成；原保存結果不變。" : state === "not_found" ? "已查不到這筆確認紀錄；不能據此判定原內容未保存，也不會重建或重送。" : state === "receipt_present" ? "紀錄仍在，尚未確認結案；請重新核對上方結果。" : "結案待確認；不先宣稱已完成。"}</p>{state !== "closed" && <button disabled={busy} onClick={() => void act(async () => { await flow.checkClosure(op); await reload(); })}>查回結案狀態</button>}</section>; })}</main>}
    {ready && route.page !== "home" && route.page !== "edit" && route.page !== "delete" && <footer><button disabled={busy} onClick={() => go({ page: "operations" })}>確認保存結果</button></footer>}
  </div>;
}
