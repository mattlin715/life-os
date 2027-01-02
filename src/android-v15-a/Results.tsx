import React from "react";
import { type Operation, type Receipt, type Request } from "./client";
import { type AFlow, terminal, type Prepared } from "./flow";
import { date } from "./library";

export const labels: Record<Receipt["state"], string> = {
  in_progress: "仍在處理",
  unknown: "保存結果待確認",
  not_applied: "這次沒有保存",
  committed_current: "已讀回保存結果",
  committed_superseded: "已保存，之後已有新版",
  committed_not_current: "已保存，之後已有新版",
  committed_result_removed: "曾保存的內容已移除",
  committed_deleted: "已完成刪除",
  not_found: "查無此操作紀錄，不能據此判定未保存",
};
const kinds: Record<Operation["kind"], string> = {
  local: "本機資料",
  ai_consume: "登記一次送出意圖",
  ai_settle: "記錄服務結果",
  ai_cleanup: "清理到期紀錄",
  record_reject: "拒絕這版 AI 內容",
  record_skip: "跳過這版問題",
  revision_purge: "清除一版舊回答",
  record_correct: "更正本人回答",
  record_delete: "移除問答",
  record_save: "留下問答、理解或已審參考",
  set_filter_terms: "更新片刻查找條件",
  set_preferences: "更新設定",
  set_moment_flags: "更新回看狀態",
  set_view_flags: "更新理解暫放與提醒",
  u_create: "留下理解",
  u_revise: "修訂理解",
  u_delete: "刪除理解",
  moment_create: "留下片刻",
  moment_create_linked: "記下後來的事",
  moment_correct: "更正片刻",
  moment_delete: "刪除片刻",
  p4_consume: "登記一次一起回看送出",
  p4_settle: "記錄一起回看結果",
  p4_accept: "接受這份觀察假設",
  p4_revise: "修訂已接受的觀察",
  p4_remove: "移除已接受的觀察",
  p4_purge: "清除舊版觀察文字",
  p4_cleanup: "清理到期的回看紀錄",
};
export function Results({
  operations,
  flow,
  open,
  run,
  busy,
}: {
  operations: Operation[];
  flow: AFlow;
  open: (o: Operation) => void;
  run: (f: () => Promise<unknown>) => void;
  busy: boolean;
}) {
  const pendingOps = operations.filter((o) => !terminal(o.view));
  const terminalOps = operations.filter((o) => terminal(o.view));
  return (
    <fieldset disabled={busy}>
      <h1>確認保存結果</h1>
      <p>
        確認只會移除操作收據，已存的片刻與理解不會改變。查不到紀錄也不代表沒有保存。
      </p>
      {pendingOps.length > 0 ? (
        <p role="note">
          目前有 {pendingOps.length} 筆尚未確認的保存操作（可能是先前中斷）。請先核對標示「保存結果待確認」的項目，再繼續流程。
        </p>
      ) : terminalOps.length > 0 ? (
        <p role="note">
          這些是已完成保存的操作收據（共 {terminalOps.length} 筆，上限 64 筆）。收據滿了會暫時擋住新操作，你可以一次清除已完成的收據。
        </p>
      ) : null}
      {terminalOps.length > 0 && (
        <button
          className="primary"
          data-act="acknowledge-all-terminal"
          onClick={() =>
            run(async () => {
              for (const op of terminalOps) {
                await flow.closeReceipt(op.view);
              }
            })
          }
        >
          全部已核對，一次清除已完成的紀錄（{terminalOps.length} 筆）
        </button>
      )}
      {(() => {
        const entries = Array.from(flow.closures.entries()).reverse();
        const closedCount = entries.filter(([, s]) => s === "closed").length;
        const otherEntries = entries.filter(([, s]) => s !== "closed");
        return (
          <>
            {closedCount === 1 && (
              <div className="panel" role="status">
                這次確認已完成，原保存結果不變。
              </div>
            )}
            {closedCount > 1 && (
              <div className="panel" role="status">
                已完成確認並清除 {closedCount} 筆收據，原保存結果不變。
              </div>
            )}
            {otherEntries.map(([op, state]) => (
              <div className="panel" key={op} role="status">
                {state === "not_found"
                  ? "已查不到這筆確認紀錄，不能據此判定原內容未保存，也不會重建或重送。"
                  : state === "receipt_present"
                    ? "紀錄仍在，請重新核對保存結果。"
                    : "結案待確認。"}
                {state !== "not_found" && (
                  <button onClick={() => run(() => flow.checkClosure(op))}>
                    查回結案狀態
                  </button>
                )}
              </div>
            ))}
          </>
        );
      })()}
      {!operations.length && <p>目前沒有待確認的操作紀錄。</p>}
      {operations.map((o) => (
        <section className="panel" key={o.view.op_id}>
          <small>
            {date(o.prepared_at)} · {kinds[o.kind] ?? "本機操作紀錄"}
          </small>
          <h2>{labels[o.view.state]}</h2>
          {o.view.result_id && (
            <button onClick={() => open(o)}>查看已存內容</button>
          )}
          {o.view.state === "unknown" && (
            <button onClick={() => run(() => flow.store.resolve(o.view.op_id))}>
              核對這次保存
            </button>
          )}
          {terminal(o.view) && (
            <button onClick={() => run(() => flow.closeReceipt(o.view))}>
              我已核對，完成這次確認
            </button>
          )}
        </section>
      ))}
    </fieldset>
  );
}
export function Removal({
  full=false,
  edit,
  confirm,
  back,
  busy,
}: {
  full?:boolean;
  edit: Prepared;
  confirm: () => void;
  back: () => void;
  busy: boolean;
}) {
  const i = edit.impact;
  const u = edit.request.kind === "u_delete";
  return (
    <fieldset disabled={busy}>
      <h1>刪除這{u ? "份理解" : "個片刻"}？</h1>
      <p>
        {u
          ? "所有版本與小提醒都會移除，原來的片刻仍會保留。"
          : "所有版本都會移除。你寫的理解與自行摘錄的文字仍會保留，出處會標記為已移除。"}
      </p>
      {full&&!u&&<p>同時清除這個片刻的查找條件、問答、AI 參考與決策摘要。已匯出的副本不會跟著移除。</p>}
      {i && (
        <section className="panel">
          <h2>會影響的內容</h2>
          <p>
            {u && i.revisions + " 個版本 · "}
            {i.source_references} 筆出處 · {i.followups} 個後來片刻連結
          </p>
          <small>
            {i.receipts} 筆保存結果 · {i.artifacts} 份相關產物 ·{" "}
            {i.historical_dependencies} 筆歷史關聯
          </small>
        </section>
      )}
      <p>刪除後無法復原。</p>
      <button className="wide" onClick={back}>
        先保留
      </button>
      <button className="wide danger" disabled={!i} onClick={confirm}>
        確認刪除{u ? "這份理解" : "這個片刻"}
      </button>
    </fieldset>
  );
}
