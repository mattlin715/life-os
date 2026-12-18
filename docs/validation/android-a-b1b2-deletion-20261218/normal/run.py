import subprocess,sys,os,json
from pathlib import Path
w=Path(__file__).parent
tag=sys.argv[1]
cmd=sys.argv[2:]
log=w/'logs'/tag
(log.with_suffix('.command.json')).write_text(json.dumps(dict(argv=cmd,cwd=os.getcwd()),indent=2))
with log.with_suffix('.stdout').open('xb') as out, log.with_suffix('.stderr').open('xb') as err:
 r=subprocess.run(cmd,stdout=out,stderr=err)
log.with_suffix('.exit').write_text(str(r.returncode)+'\n')
print(tag,r.returncode)
if r.returncode:
 print(log.with_suffix('.stdout').read_text()[-1500:],log.with_suffix('.stderr').read_text()[-1500:])
sys.exit(r.returncode)
