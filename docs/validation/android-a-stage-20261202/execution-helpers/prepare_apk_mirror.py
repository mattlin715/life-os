from pathlib import Path
import subprocess,json,os,hashlib,shutil
root=Path('/workspace/r3-governance-source');out=Path('/workspace/a-android-stage-20261202');mirror=out/'apk-source';assert not mirror.exists();mirror.mkdir()
env={**os.environ,'GIT_OPTIONAL_LOCKS':'0'}
paths=subprocess.check_output(['git','ls-files','--cached','--others','--exclude-standard','-z'],cwd=root,env=env).decode().split('\0')
manifest={}
for f in sorted(set(filter(None,paths))):
 if f.startswith(('.ai/','docs/','src-tauri/gen/android/')) or f=='.git':continue
 p=root/f
 if p.is_file():
  q=mirror/f;q.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(p,q);manifest[f]=hashlib.sha256(p.read_bytes()).hexdigest()
shutil.copytree(root/'dist',mirror/'dist');(mirror/'node_modules').symlink_to(root/'node_modules',target_is_directory=True)
(out/'APK_MIRROR_SOURCE_HASHES.json').write_text(json.dumps(manifest,indent=2)+'\n')
print('copied',len(manifest),'source files; no active workflow or Git repository copied')
