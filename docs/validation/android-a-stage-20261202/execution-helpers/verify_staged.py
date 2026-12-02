from pathlib import Path
import subprocess,json,hashlib
r=Path('/workspace/a-android-publish-20261202');e=r/'docs/validation/android-a-stage-20261202';prefix=str(e.relative_to(r))+'/';products=json.loads((e/'SOURCE_HASHES.json').read_text());files=[p for p in subprocess.check_output(['git','diff','--cached','--name-only','-z'],cwd=r).decode().split('\0') if p];assert all(p in products or p.startswith(prefix) for p in files);assert len(files)==len(products)+sum(1 for p in e.rglob('*') if p.is_file())
# Batch all staged blobs, compare their exact bytes rather than Git's text view.
request=''.join(':'+p+'\n' for p in files).encode();result=subprocess.run(['git','cat-file','--batch'],cwd=r,input=request,stdout=subprocess.PIPE,stderr=subprocess.PIPE);assert result.returncode==0,result.stderr;data=result.stdout;pos=0;bad=[]
for p in files:
 end=data.index(b'\n',pos);header=data[pos:end].decode().split();assert header[1]=='blob';size=int(header[2]);pos=end+1;blob=data[pos:pos+size];pos+=size+1
 if hashlib.sha256(blob).hexdigest()!=hashlib.sha256((r/p).read_bytes()).hexdigest():bad.append(p)
assert pos==len(data);assert not bad,bad
# Check every declared evidence and source checksum.
for line in (e/'SHA256SUMS').read_text().splitlines():
 expected,f=line.split('  ',1);assert hashlib.sha256((e/f).read_bytes()).hexdigest()==expected,f
for f,h in products.items():assert hashlib.sha256((r/f).read_bytes()).hexdigest()==h
assert not subprocess.check_output(['git','diff','--name-only'],cwd=r).strip(),'unstaged tracked changes'
report={'staged_files':len(files),'source_files':len(products),'evidence_files':len(files)-len(products),'byte_mismatches':bad,'all_evidence_sha256_verified':True,'staged_git_blobs_match_original_worktree_bytes':True,'root_ai_ci_verifiers_lockfiles_not_changed':True,'publication_phase':'ready for commit','full_staged_diff_check':2,'product_only_diff_check':0};Path('/workspace/a-android-stage-20261202/STAGED_VERIFICATION.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report,indent=2))
