const assert = require('node:assert/strict');
const fs = require('node:fs');
const vm = require('node:vm');
const path = require('node:path');
const core = fs.readFileSync(path.join(__dirname, 'locked-core.js'), 'utf8')
  .replace('__TEMPLATE_os_name__', '"android"')
  .replace('__TEMPLATE_protocol_scheme__', '"http"');
const observer = fs.readFileSync(process.argv[2], 'utf8');
async function check(locked) {
  const internal = {};
  const window = { __TAURI_INTERNALS__: internal, crypto: require('node:crypto').webcrypto };
  const context = vm.createContext({ window, Set, Uint32Array });
  vm.runInContext(core, context);
  const descriptor = Object.getOwnPropertyDescriptor(internal, 'invoke');
  if (!locked) {
    window.__TAURI_INTERNALS__ = { invoke: descriptor.value, runCallback: internal.runCallback };
    // The real function looks up IPC on the active internal object.
  }
  const api = window.__TAURI_INTERNALS__;
  let nativeCalls = 0;
  api.ipc = ({ cmd, callback }) => {
    nativeCalls++;
    assert.equal(cmd, 'v15_a_storage_status');
    internal.runCallback(callback, { state: 'ready', synthetic_only: true });
  };
  const result = vm.runInContext(observer, context);
  let observed = false;
  if (result === true) {
    await api.invoke('v15_a_storage_status');
    observed = window.__b1.calls.some(x => x.command === 'v15_a_storage_status');
  }
  console.log(JSON.stringify({
    locked, writable: descriptor.writable, configurable: descriptor.configurable,
    installResult: result, nativeCalls, observed, observerState: Boolean(window.__b1)
  }));
  if (locked) {
    assert.equal(result, false, 'Locked invoke must reject attachment before test calls');
    assert.equal(nativeCalls, 0);
    assert.equal(Boolean(window.__b1), false);
    assert.equal(api.invoke, descriptor.value);
  } else {
    assert.equal(result, true);
    assert.equal(nativeCalls, 1);
    assert.equal(observed, true);
  }
}
(async () => { await check(true); await check(false); })().catch(err => {
  console.error(err); process.exitCode = 1;
});
