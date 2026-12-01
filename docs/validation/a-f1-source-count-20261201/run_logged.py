import sys,subprocess,pathlib,json,datetime,os,time
base=pathlib.Path(__file__).resolve().parent
label=sys.argv[1];args=sys.argv[2:]
if args and args[0]=='--':args=args[1:]
path=base/'logs'/(label+'.log')
if path.exists():raise SystemExit('refuse overwrite '+str(path))
started=datetime.datetime.now(datetime.timezone.utc).isoformat();t=time.monotonic()
with path.open('wb') as log:
 try:
  p=subprocess.run(args,stdout=log,stderr=subprocess.STDOUT);code=p.returncode
 except Exception as e:
  log.write((type(e).__name__+': '+str(e)+'\n').encode());code=127
record={'label':label,'command':args,'cwd':os.getcwd(),'started_at':started,'finished_at':datetime.datetime.now(datetime.timezone.utc).isoformat(),'duration_seconds':round(time.monotonic()-t,3),'exit_code':code,'log':str(path)}
(base/'logs'/(label+'.json')).write_text(json.dumps(record,indent=2)+'\n')
with (base/'commands.jsonl').open('a') as f:f.write(json.dumps(record)+'\n')
print(json.dumps(record));print(path.read_text(errors='replace')[-1800:]);sys.exit(code if code>=0 else 128-code)
