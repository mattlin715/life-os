// Usage: node inspect.mjs <apk> <unstripped-so> <tauri-codegen-assets> <dist>
import { readFileSync as read, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { brotliDecompressSync } from 'node:zlib';
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import assert from 'node:assert/strict';
const [apk, lib, cache, dist] = process.argv.slice(2);
const sha = x => createHash('sha256').update(x).digest('hex');
const run = (bin,...args) => execFileSync(bin,args,{maxBuffer:100*1024*1024});
const sign = run('apksigner','verify','--verbose','--print-certs',apk).toString();
assert(sign.includes('Number of signers: 1') && sign.includes('v2 scheme (APK Signature Scheme v2): true'));
run('zipalign','-c','-P','16','4',apk);
const badge = run('aapt','dump','badging',apk).toString();
const manifest = run('aapt','dump','xmltree',apk,'AndroidManifest.xml').toString();
const permissions = run('aapt','dump','permissions',apk).toString();
assert(badge.includes("name='com.lifeos.review.v15.a' versionCode='17' versionName='0.3.16'"));
assert(badge.includes("sdkVersion:'24'") && badge.includes("targetSdkVersion:'36'"));
assert.deepEqual(permissions.match(/^uses-permission.*$/gm),["uses-permission: name='com.lifeos.review.v15.a.DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION'"]);
for (const key of ['allowBackup','usesCleartextTraffic']) assert(manifest.split('\n').find(l=>l.includes(key)).endsWith('0x0'));
assert(!/FileProvider|E: instrumentation|android.permission.INTERNET/.test(manifest));
assert.equal(manifest.match(/E: provider/g)?.length,1);
assert(/E: provider.*?androidx.startup.InitializationProvider.*?android:exported[^\n]+0x0\n/s.test(manifest));
assert(/windowSoftInputMode[^\n]+0x10\n/.test(manifest));
const entries = run('unzip','-Z1',apk).toString().trim().split('\n');
const libraries = entries.filter(x=>x.endsWith('.so'));
assert.deepEqual(libraries,['lib/arm64-v8a/liblife_os_lib.so']);
const so=run('unzip','-p',apk,libraries[0]);
assert(so.equals(read(lib)));
const dex=run('unzip','-p',apk,'classes*.dex');
for (const s of ['v15_a_submit','v15_a_storage_status','v15_a_acknowledge_operation']) assert(so.includes(s));
for(const s of ['v15_a_diagnostic','v15_a_fixture_worker','AndroidJUnitRunner','v15_month_browser_fixture','__LIFEOS_A_DIAGNOSTIC__']) assert(!dex.includes(s)&&!so.includes(s),s);
const assets={};
const files=['index.html', ...readdirSync(join(dist,'assets')).sort().map(n=>'assets/'+n)];
const embedded=readdirSync(cache).map(n=>read(join(cache,n))).filter(b=>so.includes(b));
assert.equal(embedded.length,files.length);
for (const f of files) {
  const buf=read(join(dist,f));
  const matches=embedded.filter(b=>brotliDecompressSync(b).equals(buf));
  assert.equal(matches.length,1,f);
  assert(!/fixtureCall|__LIFEOS_A_DIAGNOSTIC__|localhost:1420|127\.0\.0\.1:1420/.test(buf.toString()));
  assets[f]={sha256:sha(buf),brotli_sha256:sha(matches[0]),bytes:buf.length};
}
const bytes=read(apk);
console.log(JSON.stringify({version:'0.3.16',versionCode:17,package:'com.lifeos.review.v15.a',min:24,target:36,
  bytes:bytes.length,sha256:sha(bytes),debug:true,v2:true,signer_sha256:sign.match(/certificate SHA-256 digest: (\w+)/)[1],
  permissions:permissions.trim().split('\n'),provider:'androidx.startup.InitializationProvider (non-exported)',
  libraries,library_sha256:sha(so),assets},null,2));
