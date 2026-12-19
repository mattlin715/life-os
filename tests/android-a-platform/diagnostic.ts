// Copied only into the diagnostic build mirror, alongside client.ts.
import type { AClient, Request, Receipt, Operation } from "./client";

// Frozen f57f350a snapshot. Closed operations and removed IDs remain protected too.
const baseline = [
  ["ua_2586060af845ae917dc3de1b87615887", "a-moment-0d280ec282b35f08590ce04dc9c80324", "v5sr_175fa2537980385cffee862deb5425f8c7ebead41bf98a2298f802385cb7fefd", "committed_current", "moment_create"],
  ["ua_bb4b4a2d667470d30e8202de49df9a0a", "u_355cfff962ab3ed3977861d46015cdb5", "ur_1849a0798bb13a2e9b5ec953a8244186", "committed_current", "u_create"],
  ["ua_bb30a9e737c03eea5ab041ed860be1aa", "a-moment-77494df34542acfb1a44541beddcbb0b", "v5sr_2797f1a6c8bf8dafbbb925466d3d39f01884a82322327089f7c08ccdf3009e50", "committed_current", "moment_create"],
  ["ua_37c31de0f79cb10840f229b7b0397e31", "u_0461420b507ca715e1ca51a3e199d12f", "ur_8db4f22dd67701d16865d1384d68404d", "committed_superseded", "u_create"],
  ["ua_4c7b43d2000933e36dd31a54aed09c06", "u_0461420b507ca715e1ca51a3e199d12f", "ur_76f784403d536bbe9f17b98be637fbc8", "committed_superseded", "u_revise"],
  ["ua_a00a5159a1636504367676aa762a8325", "a-moment-631fbb91d76569d7a8fe9abee3a9558f", "v5sr_7d80ec29e50e956327a0849e00cbee01cc65e3a753303ddea51f59ab4595e3f4", "committed_current", "moment_create"],
  ["ua_f7d31f15b9ffbeb60719c8f478f6d28b", null, null, "committed_result_removed", "moment_create_linked"],
  ["ua_399b11ed8041d422ebbd29c403846d5d", "u_0461420b507ca715e1ca51a3e199d12f", "ur_3205412275ca5dae5317934eab93cef7", "committed_superseded", "u_revise"],
  ["ua_abc8eb9b4f24add6eafc93c7e5bcc48f", "a-moment-c2e0dc379147583d38ecda503843ff94", "v5sr_a4a329aa575fca82e603855857051cb0e616415494a93d66123ace441ab41fa4", "committed_current", "moment_create"],
  ["ua_1ea5dbbee92f5647012bf0d3a39ed343", null, null, "committed_result_removed", "moment_correct"],
  ["ua_6879421a8e90ed38f422a6e118c63dfc", "u_0461420b507ca715e1ca51a3e199d12f", "ur_0db8250e59ab1dbe5f2bcedbf86a71fd", "committed_superseded", "u_revise"],
  ["ua_a919099501fce9515a5838e54199b8c0", null, null, "not_applied", "moment_delete"],
  ["ua_7a11308ee5bdf21d81eab16720074283", null, null, "committed_deleted", "moment_delete"],
  ["ua_8625c24566e598dfd2cbe9bc75dd8a2f", null, null, "committed_deleted", "moment_delete"],
  ["ua_d6a4e5486ffc1c32df7fe0a03ef862f0", "u_0461420b507ca715e1ca51a3e199d12f", "ur_ee9a3dc71dae171b88c1f3fea5542616", "committed_current", "u_revise"],
];
const protectedValues = new Set([...baseline.flat(),
  "a-moment-93533082fc50ed482210c70a67e82915",
  "a-moment-bef1337a83bb3c047f88029b0043b9dc",
  "a-moment-f32e60b301d33be10952801402f209bf",
  "ua_e36e1538636ffbe5ed99de13b84da884",
  "ua_fecd90654a454d124d7db36f1c849a18",
  "v5sr_25c449ef167908dcd67a2100481570ca47d0234a93c07eb121bc5f83cc18d5eb",
  "v5sr_529a46b5e4dd20dd007ff197ad8a7a554ad1b411ac701085610c79604703519b",
  "v5sr_5ab1b23ca4d8c70ed051d7444a1b9e89fc289d504d71b5583e60ab69572fd270",
  "v5sr_613bea95668b3c49cbbd5a22e29e1900b49ef71f60eee8c5e2b92ecefc490498",
]);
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
    check(new Set(rows.map(o=>o.view.op_id)).size === rows.length);
    for (const [op,id,revision,state,kind] of baseline) {
      const entry = rows.find(x=>x.view.op_id === op);
      check(entry && entry.kind === kind);
      const row = entry.view;
      check(row.state === state && row.result_id === id && row.revision === revision);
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
      check(rows.every(o=>baseline.some(([op])=>op===o.view.op_id) || receipts.has(o.view.op_id)));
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
