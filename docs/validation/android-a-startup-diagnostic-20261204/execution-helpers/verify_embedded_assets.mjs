import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import zlib from 'node:zlib';
import assert from 'node:assert/strict';
const out='/workspace/a-android-startup-diagnostic-20261204';
const dep=fs.readFileSync(out+'/evidence/compiled-context/liblife_os_lib.d','utf8');
const files=[...new Set(dep.match(/\/[^\s]+\/tauri-codegen-assets\/[^\s]+/g)||[])];
const sha=b=>crypto.createHash('sha256').update(b).digest('hex');
const decoded=files.map(file=>{const bytes=fs.readFileSync(file);let content,encoding;try{content=zlib.brotliDecompressSync(bytes);encoding='brotli';}catch{content=bytes;encoding='plain';}return {file,bytes,content,encoding};});
const assets=JSON.parse(fs.readFileSync(out+'/ASSET_SOURCE_HASHES.json'));
const matches=[];
for(const [name,hash] of Object.entries(assets)){
 if(name==='index.html')continue;
 const found=decoded.find(x=>sha(x.content)===hash);
 assert(found,'compiled dependency bytes missing exact new web asset '+name);
 matches.push({web_asset:name,sha256:hash,compiled_dependency:found.file,encoding:found.encoding,compiled_bytes_sha256:sha(found.bytes)});
}
assert.equal(matches.length,4);
assert(matches.some(x=>x.web_asset.startsWith('assets/AndroidAApp-')&&x.web_asset.endsWith('.js')));
const entry=Object.keys(assets).find(x=>x.startsWith('assets/index-')&&x.endsWith('.js'));
assert(entry);
const html=decoded.find(x=>x.file.endsWith('.html')&&x.content.includes(path.basename(entry)));
assert(html,'compiled HTML must reference the new entry bundle');
const result={status:'passed',method:'decode only compiler dep-info referenced cache files using Node built-in Brotli; compare exact SHA-256 with frozen new web assets',matches,compiled_html:{file:html.file,decoded_sha256:sha(html.content),contains_new_entry_bundle:true},cache_files_referenced:files.length,interpretation:'Other old files remaining in the codegen cache are not claimed as embedded. HTML may be transformed by Tauri; raw input and compiler bytes are both preserved.'};
fs.writeFileSync(out+'/COMPILED_ASSET_BYTE_BINDING.json',JSON.stringify(result,null,2)+'\n');
console.log(JSON.stringify({status:result.status,exact_web_assets:matches.length,compiled_cache_dependencies:files.length,html_references_new_entry:true},null,2));
