from pathlib import Path
import urllib.request,urllib.error,json,hashlib,time
b=Path(__file__).resolve().parent;raw=json.loads((b/'evidence/DRIVE_RECEIPTS.json').read_text());uri=raw['download_back']['structuredContent']['file_uri'];url=uri['download_url'];target=b/'download-back.apk';assert not target.exists();expected=json.loads((b/'UPLOAD_PLAN.json').read_text());record={'method':'official Drive fetch raw-file transfer reference; private URL not printed/published; unchanged restricted Drive destination','expected_size':expected['bytes'],'expected_sha256':expected['sha256']}
try:
 digest=hashlib.sha256();size=0
 with urllib.request.urlopen(url,timeout=40) as response,target.open('xb') as output:
  record['HTTP_status']=response.status
  for chunk in iter(lambda:response.read(1024*1024),b''):
   size+=len(chunk)
   if size>expected['bytes']:raise ValueError('unexpected_size')
   output.write(chunk);digest.update(chunk)
 record.update({'actual_bytes':size,'actual_sha256':digest.hexdigest(),'status':'passed' if size==expected['bytes'] and digest.hexdigest()==expected['sha256'] else 'failed'})
except Exception as e:
 record.update({'status':'blocked_or_failed','exception_type':type(e).__name__,'HTTP_error_code':getattr(e,'code',None),'partial_file_bytes':target.stat().st_size if target.exists() else None,'note':'No retry, proxy/security/policy changes or alternative delivery. Private transfer URL excluded from error output.'})
(b/'evidence/DOWNLOAD_BACK.json').write_text(json.dumps(record,indent=2)+'\n');print(json.dumps(record,indent=2))
