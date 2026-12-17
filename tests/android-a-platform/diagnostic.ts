// Copied only into the diagnostic build mirror, alongside client.ts.
import type { AClient, Request, Receipt, Operation } from "./client";

const baseline = [
  ["ua_2586060af845ae917dc3de1b87615887", "a-moment-0d280ec282b35f08590ce04dc9c80324", "v5sr_175fa2537980385cffee862deb5425f8c7ebead41bf98a2298f802385cb7fefd"],
  ["ua_bb4b4a2d667470d30e8202de49df9a0a", "u_355cfff962ab3ed3977861d46015cdb5", "ur_1849a0798bb13a2e9b5ec953a8244186"],
  ["ua_bb30a9e737c03eea5ab041ed860be1aa", "a-moment-77494df34542acfb1a44541beddcbb0b", "v5sr_2797f1a6c8bf8dafbbb925466d3d39f01884a82322327089f7c08ccdf3009e50"],
];
const protectedValues = new Set(baseline.flat());
type Effect = {request: Request; result: Receipt};
type Gate = {command: string; mode: "holdAfter" | "rejectAfter" | "rejectBefore"};
function check(value: unknown): asserts value {
  if (!value) throw new Error("diagnostic_guard_refused");
}
function key(value: unknown): string {
  if (Array.isArray(value)) return "[" + value.map(key).join(",") + "]";
  if (value && typeof value === "object") {
    return JSON.stringify(Object.entries(value).sort(([a], [b]) => a.localeCompare(b)).map(([k,v]) => [k,key(v)]));
  }
  return JSON.stringify(value);
}

export function diagnosticStore(client: AClient): AClient {
  const host = window as Window & {__b1?: typeof bridge};
  const calls: object[] = [], effects: Effect[] = [];
  const revisions = new Map<string, Set<string>>();
  const receipts = new Map<string, Receipt>();
  const handles = new Map<string,string>();
  let mounted = false, armed = false, mark = "", epoch = 0;
  function live() {
    check(armed && mounted && bridge.rpc === rpc && bridge.attach === attach && host.__b1 === bridge && bridge.calls === calls && bridge.effects === effects);
  }
  function own(id: string, revision: string) {
    check(!protectedValues.has(id) && revisions.get(id)?.has(revision));
  }
  function validate(r: Request) {
    check(mark && r && typeof r === "object");
    if ("id" in r) own(r.id,r.expected);
    if ("understanding" in r) own(r.understanding,r.expected);
    switch (r.kind) {
      case "moment_delete": case "u_delete":
        own(r.id,r.expected); break;
      case "moment_correct": case "moment_create_linked": case "moment_create":
        if (r.kind === "moment_correct") own(r.id,r.expected);
        if (r.kind === "moment_create_linked") own(r.understanding,r.expected);
        check(r.content.startsWith(mark)); break;
      case "u_create": case "u_revise":
        if (r.kind === "u_revise") own(r.id,r.expected);
        check(r.body.startsWith(mark) && r.title === null && r.sources.length);
        for (const s of r.sources) {
          if (s.action === "add") own(s.source,s.revision);
          else check(s.action === "keep" && r.kind === "u_revise" && Number.isInteger(s.ordinal) && s.ordinal > 0);
        }
        break;
      default: throw new Error("unknown_fixture_kind");
    }
  }
  function register({request:r,result:v}: Effect) {
    validate(r);
    check(v.op_id && !protectedValues.has(v.op_id) && !receipts.has(v.op_id));
    if (r.kind === "moment_delete" || r.kind === "u_delete") {
      check(v.state === "committed_deleted" && !v.result_id);
      revisions.delete(r.id);
    } else {
      check(v.state === "committed_current" && v.result_id && v.revision);
      check(!protectedValues.has(v.result_id) && !protectedValues.has(v.revision));
      if ("id" in r) check(v.result_id === r.id);
      else check(!revisions.has(v.result_id));
      const known = revisions.get(v.result_id) ?? new Set<string>();
      known.add(v.revision);
      revisions.set(v.result_id,known);
    }
    receipts.set(v.op_id,v);
  }
  async function observe<T>(command: string, read: () => Promise<T>): Promise<T> {
    calls.push({command,phase:"call"});
    try {
      const v = await read();
      calls.push({command,phase:"native_reply"});
      return v;
    } catch(error) {
      calls.push({command,phase:"native_error",error:String(error)});
      throw error;
    }
  }
  async function write<T>(command: string, send: () => Promise<T>, record: (v:T)=>void) {
    live();
    const generation = epoch;
    const gate = bridge.gate?.command === command ? bridge.gate : null;
    if (gate) bridge.gate = null;
    if (gate?.mode === "rejectBefore") {
      calls.push({command,phase:"delivery_refused_before_native"});
      throw new Error("proof_delivery_refused_before_native");
    }
    const value = await observe(command,send);
    live();
    check(epoch === generation);
    record(value);
    if (gate) {
      bridge.gateResult = value;
      if (gate.mode === "rejectAfter") throw new Error("proof_reply_lost_after_native");
      if (gate.mode === "holdAfter") return new Promise<T>(resolve => { bridge.release = () => resolve(value); });
    }
    return value;
  }
  const store: AClient = Object.freeze<AClient>({
    ...client,
    async ready() {
      const value = await observe("v15_a_storage_status",client.ready);
      mounted = value.state === "ready" && value.synthetic_only === true;
      return value;
    },
    operations: async () => {
      const rows = await observe("v15_a_operation_list",client.operations);
      bridge.lastOps = rows;
      return rows;
    },
    async begin(request) {
      live(); validate(request);
      const snapshot: Request = JSON.parse(JSON.stringify(request));
      return write("v15_a_begin_edit",()=>client.begin(snapshot),v=>{
        check(v.handle && !handles.has(v.handle));
        handles.set(v.handle,key(snapshot));
      });
    },
    async abandon(handle) {
      live(); check(handles.delete(handle));
      return write("v15_a_abandon_edit",()=>client.abandon(handle),()=>{});
    },
    async submit(handle,request) {
      live(); validate(request);
      const snapshot: Request = JSON.parse(JSON.stringify(request));
      check(handles.get(handle) === key(snapshot) && handles.delete(handle));
      return write("v15_a_submit",()=>client.submit(handle,snapshot),result=>{
        const row = {request:snapshot,result};
        register(row); effects.push(row);
      });
    },
    async acknowledge(op) {
      live();
      check(op === bridge.confirm && receipts.has(op) && !protectedValues.has(op));
      bridge.confirm = null;
      const current = await store.status(op);
      live();
      check(current.op_id === op && current.state.startsWith("committed_") && receipts.has(op));
      return write("v15_a_acknowledge_operation",()=>client.acknowledge(op),v=>{
        check(v.closure === "closed"); receipts.delete(op);
      });
    },
    async resolve() { throw new Error("no_pending_resolution_in_this_suite"); }
  });

  // Only this allowlist is callable by the Java runner. No arbitrary invoke.
  async function rpc(c: string, a: Record<string,any>) {
    switch(c) {
      case "v15_a_storage_status": return observe("v15_a_storage_status",client.ready);
      case "v15_a_operation_list": return store.operations();
      case "v15_a_operation_status": return store.status(a.opId);
      case "v15_a_moment_get": return store.moment(a.id,a.revision);
      case "v15_a_understanding_get": return store.understanding(a.id,a.revision);
      case "v15_a_begin_edit": return store.begin(a.request);
      case "v15_a_submit": return store.submit(a.handle,a.request);
      default: throw new Error("unsupported_diagnostic_rpc");
    }
  }
  async function attach(run: string, prior: Effect[], finalReadOnly: boolean) {
    armed = false;
    const generation = ++epoch;
    handles.clear(); receipts.clear(); revisions.clear();
    bridge.gate = null; bridge.confirm = null;
    delete bridge.gateResult; delete bridge.release;
    check(mounted);
    check(/^b1b2-ui-[0-9]{8}T[0-9]{6}-[a-f0-9]{8}$/.test(run));
    mark = "b1b2-" + run + "-";
    const offset = calls.length;
    const ready = await rpc("v15_a_storage_status",{}) as Awaited<ReturnType<AClient["ready"]>>;
    const rows = await store.operations();
    check(ready.state === "ready" && ready.synthetic_only === true);
    for (const [op,id,revision] of baseline) {
      const row = rows.find(x=>x.view.op_id === op)?.view;
      check(row?.state === "committed_current" && row.result_id === id && row.revision === revision);
    }
    check(!rows.some(o=>["unknown","in_progress"].includes(o.view.state)));
    if (!finalReadOnly) {
      // The runner supplies its in-memory ledger, never an arbitrary ID allowlist.
      // Reconcile live results to native readbacks before restoring any authority.
      for (const e of prior) {
        const {request:r,result:v} = e;
        register(e);
        const row = rows.find(x=>x.view.op_id === v.op_id);
        if (!row) {
          // Closed operations carry no authority for later acknowledgement.
          receipts.delete(v.op_id);
          continue;
        }
        check(row.kind === r.kind && row.view.result_id === v.result_id && row.view.revision === v.revision);
      }
      for (const [id,versions] of revisions) {
        const last = prior.filter(e=>e.result.result_id===id).pop()!;
        const r = last.request;
        if ("body" in r) {
          const u = await store.understanding(id);
          check(u.id === id && u.body === r.body && versions.has(u.revision) && u.revision === last.result.revision);
        } else {
          const m = await store.moment(id);
          check("content" in r && m.id === id && m.content === r.content && m.revision === last.result.revision);
        }
      }
      check(rows.every(o=>protectedValues.has(o.view.op_id) || receipts.has(o.view.op_id)));
    }
    const trace = calls.slice(offset);
    check(["v15_a_storage_status","v15_a_operation_list"].every(command =>
      trace.some(x=>key(x)===key({command,phase:"native_reply"}))));
    check(generation === epoch && host.__b1 === bridge && bridge.calls === calls && bridge.effects === effects);
    armed = !finalReadOnly;
    return {generation,ready,trace,protected_count:baseline.length,armed};
  }
  const bridge = {
    rpc,attach,calls,effects,results:{} as Record<string,unknown>,lastOps:[] as Operation[],
    gate:null as Gate|null,confirm:null as string|null,
    gateResult:undefined as unknown,release:undefined as (()=>void)|undefined,
    owns:(op:string)=>receipts.has(op),disarm:()=>{armed=false;epoch++;handles.clear();}
  };
  check(!host.__b1);
  host.__b1 = bridge;
  return store;
}
