from pathlib import Path
import shutil,subprocess,hashlib,json,sys
b=Path('/workspace/a-android-startup-diagnostic-20261204');s=Path('/workspace/a-android-publish-20261202');m=b/'apk-source';node='/workspace/a-android-stage-20261202/tools/node-24.18.0/bin/node'
for folder in ['src','src-tauri/src','src-tauri/schema','src-tauri/capabilities']:shutil.copytree(s/folder,m/folder,dirs_exist_ok=True)
for name in ['package.json','pnpm-lock.yaml','vite.config.ts','tsconfig.json','src-tauri/Cargo.toml','src-tauri/Cargo.lock','src-tauri/tauri.conf.json','src-tauri/tauri.android-a.conf.json']:shutil.copyfile(s/name,m/name)
commands=[[node,'node_modules/vitest/vitest.mjs','run','src/android-v15-a/view.test.ts','src/android-v15-a/flow.test.ts','src/android-v15-a/draft.test.ts','--maxWorkers=2'],[node,'node_modules/typescript/bin/tsc'],[node,'node_modules/vite/bin/vite.js','build','--mode','android-v15-understanding-a']]
for argv in commands:
 print(json.dumps({'argv':argv,'cwd':str(m)}),flush=True);r=subprocess.run(argv,cwd=m);print('actual exit',r.returncode,flush=True)
 if r.returncode:sys.exit(r.returncode)
(b/'ASSET_SOURCE_HASHES.json').write_text(json.dumps({str(p.relative_to(m/'dist')):hashlib.sha256(p.read_bytes()).hexdigest() for p in (m/'dist').rglob('*') if p.is_file()},indent=2)+'\n')
