import type { AClient, Edit, Receipt, Request } from "./client";

export const terminal = (r: Receipt): boolean => r.state === "not_applied" || r.state.startsWith("committed_");
export type Business = { state: "idle" | "saving" | "saved" | "unknown" | "not_applied"; result?: Receipt };
export type Closure = "closing" | "closed" | "pending_confirmation" | "receipt_present" | "not_found";
export type Prepared = Edit & { request: Request };
// RAM-only equality/snapshot, never a persisted digest or replay record.
function stable(value: unknown): string {
  if (Array.isArray(value)) return `[${value.map(stable).join(",")}]`;
  if (value && typeof value === "object") return `{${Object.entries(value).sort(([a], [b]) => a < b ? -1 : a > b ? 1 : 0).map(([k, v]) => `${JSON.stringify(k)}:${stable(v)}`).join(",")}}`;
  return JSON.stringify(value);
}
function snapshot(request: Request): Request {
  const copy = JSON.parse(JSON.stringify(request)) as Request;
  function freeze(value: unknown) { if (value && typeof value === "object") { Object.values(value).forEach(freeze); Object.freeze(value); } }
  freeze(copy); return copy;
}
export class AFlow {
  business: Business = { state: "idle" };
  priorUnknown = false;
  readonly closures = new Map<string, Closure>();
  private pending: { key: string; promise: Promise<Receipt> } | null = null;
  private listeners = new Set<() => void>();
  constructor(readonly store: AClient) {}
  subscribe(listener: () => void) { this.listeners.add(listener); return () => { this.listeners.delete(listener); }; }
  private notify() { this.listeners.forEach(fn => fn()); }
  async prepare(request: Request): Promise<Prepared> {
    const immutable = snapshot(request);
    return { ...await this.store.begin(immutable), request: immutable };
  }
  async cancel(edit: Prepared): Promise<void> {
    if (this.pending) throw new Error("saving_in_progress");
    await this.store.abandon(edit.handle);
  }
  beginNewIntent(): void {
    if (this.pending) throw new Error("saving_in_progress");
    if (this.business.state === "unknown") this.priorUnknown = true;
    this.business = { state: "idle" }; this.notify();
    // Explicitly opening a new intent neither resolves nor replays the old one.
  }
  save(request: Request): Promise<Receipt> { return this.execute(stable(request), () => this.prepare(request)); }
  confirm(edit: Prepared): Promise<Receipt> { return this.execute(edit.handle + stable(edit.request), async () => edit); }
  private execute(key: string, prepare: () => Promise<Prepared>): Promise<Receipt> {
    if (this.pending) return this.pending.key === key ? this.pending.promise : Promise.reject(new Error("saving_in_progress"));
    this.business = { state: "saving" }; this.notify();
    let submitted = false;
    const promise = (async () => {
      try {
        const edit = await prepare();
        submitted = true;
        const result = await this.store.submit(edit.handle, edit.request);
        this.business = result.state.startsWith("committed_") ? { state: "saved", result } : result.state === "not_applied" ? { state: "not_applied", result } : { state: "unknown", result };
        return result;
      } catch (error) {
        this.business = { state: submitted ? "unknown" : "idle" };
        throw error;
      } finally { this.pending = null; this.notify(); }
    })();
    this.pending = { key, promise }; return promise;
  }
  async closeReceipt(view: Receipt): Promise<void> {
    // A closure attempt NEVER changes the separately verified business result.
    let current: Receipt;
    try { current = await this.store.status(view.op_id); }
    catch { this.closures.set(view.op_id, "pending_confirmation"); this.notify(); return; }
    if (!terminal(current) || stable(current) !== stable(view)) {
      this.closures.set(view.op_id, "pending_confirmation"); this.notify(); return;
    }
    this.closures.set(view.op_id, "closing"); this.notify();
    try { await this.store.acknowledge(view.op_id); this.closures.set(view.op_id, "closed"); }
    catch { this.closures.set(view.op_id, "pending_confirmation"); }
    this.notify();
  }
  async checkClosure(op: string): Promise<void> {
    try {
      const current = await this.store.status(op);
      this.closures.set(op, current.state === "not_found" ? "not_found" : terminal(current) ? "receipt_present" : "pending_confirmation");
    } catch { this.closures.set(op, "pending_confirmation"); }
    this.notify();
  }
}
