from pathlib import Path
import subprocess,json,time,hashlib
b=Path('/workspace/a-android-b1b2-postmortem-20261216');label='remaining-host-'+str(time.time_ns());prefix=b/'logs'/label
script='''set -eu
cargo --version
cargo test --config 'profile.test.package.life-os.debug=0' --config 'profile.test.package.life-os.strip="debuginfo"' --locked --jobs 2 --manifest-path src-tauri/Cargo.toml --lib --no-run --message-format=json > /evidence/b1b2-remaining-build.jsonl
python3 - <<'INNER'
import json,pathlib,subprocess,sys
p=pathlib.Path('/evidence/b1b2-remaining-build.jsonl');rows=[json.loads(x) for x in p.read_text().splitlines() if x.startswith('{')]
bins=[x['executable'] for x in rows if x.get('reason')=='compiler-artifact' and x.get('executable') and x['target']['name']=='life_os_lib'];assert len(bins)==1,bins
args=[bins[0],'schema_v5_migration::a_f1_host::tests::platform_remaining_selection_preserves_exact_unfinished_cases','--nocapture','--test-threads=1','--exact']
r=subprocess.run(args,stdout=subprocess.PIPE,stderr=subprocess.STDOUT);pathlib.Path('/evidence/b1b2-remaining-tests.log').write_bytes(r.stdout);text=r.stdout.decode(errors='replace');print(text,flush=True)
result={'argv':args,'exit':r.returncode,'scope':'one fixed-selection regression; not a full baseline','expected_hits':1,'actual_hit_check':('test result: ok. 1 passed;' in text)};pathlib.Path('/evidence/b1b2-remaining-RESULT.json').write_text(json.dumps(result,indent=2));assert result['actual_hit_check'] and r.returncode==0,result
INNER
'''
args=['python','/workspace/a-f1-native-baseline-20261129/docker.py','exec','--env','CARGO_INCREMENTAL=0','--env','CARGO_NET_OFFLINE=true','--env','AF1_EVIDENCE_DIR=/evidence/b1b2-remaining-fixtures','--workdir','/evidence/b1b2-r07-source','--user','1000:1000','a-android-stage-20261202','bash','-c',script]
rec={'argv':args,'started':time.time()};prefix.with_suffix('.command.json').write_text(json.dumps(rec,indent=2)+'\n')
with prefix.with_suffix('.stdout').open('wb') as o,prefix.with_suffix('.stderr').open('wb') as e:r=subprocess.run(args,stdout=o,stderr=e)
rec.update(exit=r.returncode,finished=time.time());prefix.with_suffix('.result.json').write_text(json.dumps(rec,indent=2)+'\n');print(label,rec['exit']);print(prefix.with_suffix('.stdout').read_text(errors='replace')[-2000:]);print(prefix.with_suffix('.stderr').read_text(errors='replace')[-3000:]);raise SystemExit(r.returncode)
