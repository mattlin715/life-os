// Exercise the exact diagnostic JS chunk against a counting client, never a device.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
const bytes = readFileSync(process.argv[2]);
const {diagnosticStore} = await import('data:text/javascript;base64,'+bytes.toString('base64'));
const original = JSON.parse(readFileSync(process.argv[3]));
const run = "b1b2-ui-20261217T155555-01234567";
const req = {kind:"moment_create",content:"b1b2-"+run+"-source"};
const writes = [];
const rows = structuredClone(original);
const result = {op_id:"new-operation",state:"committed_current",result_id:"new-moment",revision:"new-rev"};
const fake = {
  ready: async()=>({state:"ready",synthetic_only:true}),
  moment:async()=>({id:result.result_id,revision:result.revision,content:req.content}),
  operations: async()=>structuredClone(rows),
  status:async op=>rows.find(r=>r.view.op_id===op).view,
  begin: async r=>{writes.push("begin");return {handle:"new-handle"};},
  submit: async (h,r)=>{writes.push("submit");rows.push({kind:r.kind,view:result});return result;},
  abandon:async()=>writes.push("abandon"),
  acknowledge:async()=>{writes.push("ack");return {closure:"closed"};},
  resolve:async()=>writes.push("resolve")
};
let count=0;
async function denied(name,action) {
  const before=writes.length;
  await assert.rejects(action);
  assert.equal(writes.length,before,name);
  console.log(name,"refused; additional native writes 0");count++;
}
globalThis.window={};
const store=diagnosticStore(fake);
const b=window.__b1;
const direct=(request)=>b.rpc("v15_a_begin_edit",{request});
await denied("before mount",()=>b.attach(run,[],false));
await store.ready();
await denied("before handshake UI",()=>store.begin(req));
await denied("before handshake RPC",()=>direct(req));
const last=rows.pop();
await denied("protected receipt missing",()=>b.attach(run,[],false));
await denied("after failed handshake",()=>direct(req));
rows.push(last);
const savedState=last.view.state;
last.view.state="committed_deleted";
await denied("protected state drift",()=>b.attach(run,[],false));
last.view.state=savedState;
rows.push(structuredClone(last));
await denied("duplicate baseline op",()=>b.attach(run,[],false));
rows.pop();
const mounted = await b.attach(run,[],false);
assert(mounted.armed && mounted.protected_count===15);
for(const {view:v} of original) {
  const old={kind:"moment_delete",id:v.result_id,expected:v.revision};
  await denied("old ID UI",()=>store.begin(old));
  await denied("old ID RPC",()=>direct(old));
  await denied("old source",()=>direct({kind:"u_create",title:null,body:req.content,sources:[{action:"add",source:v.result_id,revision:v.revision,role:"start"}]}));
  b.confirm=v.op_id;
  await denied("protected receipt",()=>store.acknowledge(v.op_id));
}
await denied("foreign fixture",()=>direct({...req,content:"other"}));
await denied("unknown handle UI",()=>store.submit("old",req));
await denied("unknown handle RPC",()=>b.rpc("v15_a_submit",{handle:"old",request:req}));
await denied("unknown abandon",()=>store.abandon("old"));
b.confirm="foreign";
await denied("unknown receipt",()=>store.acknowledge("foreign"));
await denied("resolution",()=>store.resolve("foreign"));
await denied("arbitrary direct ack",()=>b.rpc("v15_a_acknowledge_operation",{opId:"foreign"}));
const {handle}=await direct(req);
await denied("same handle different input",()=>store.submit(handle,{...req,content:req.content+"-changed"}));
b.gate={command:"v15_a_submit",mode:"holdAfter"};
const saved=store.submit(handle,req);
await new Promise(r=>setImmediate(r));
assert.equal(b.effects.length,1); assert.deepEqual(b.gateResult,result); b.release();await saved;
await denied("reused handle",()=>store.submit(handle,req));
b.disarm();
await denied("after activity destroyed",()=>direct(req));
globalThis.window={};
const rebuilt=diagnosticStore(fake);
await rebuilt.ready();
const next=window.__b1;
await denied("recreated before handshake",()=>rebuilt.begin(req));
await denied("unreconciled ledger",()=>next.attach(run,[],false));
await next.attach(run,b.effects,false);
await denied("no explicit terminal confirmation",()=>rebuilt.acknowledge(result.op_id));
next.confirm=result.op_id;
next.gate={command:"v15_a_acknowledge_operation",mode:"rejectBefore"};
await denied("closure refused before native",()=>rebuilt.acknowledge(result.op_id));
next.confirm=result.op_id;
next.gate={command:"v15_a_acknowledge_operation",mode:"rejectAfter"};
await assert.rejects(rebuilt.acknowledge(result.op_id),/proof_reply_lost/);
assert.deepEqual(writes,["begin","submit","ack"]);
next.confirm=result.op_id;
await denied("no double ack",()=>rebuilt.acknowledge(result.op_id));
await next.attach(run,[],true);
await denied("final read-only",()=>rebuilt.begin(req));
await next.attach(run,b.effects,false);
delete window.__b1;
await denied("lost observer UI",()=>rebuilt.begin(req));
await denied("lost observer RPC",()=>next.rpc("v15_a_begin_edit",{request:req}));
console.log(JSON.stringify({refusals:count,allowedFakeCalls:writes,deviceCalls:0}));
