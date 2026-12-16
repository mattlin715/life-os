from pathlib import Path
import struct,subprocess,shutil,hashlib,json
b=Path('/workspace/a-android-b1b2-postmortem-20261216');p=b/'apk-source/src-tauri/gen/android';source=p/'app/src/main/jniLibs/arm64-v8a/liblife_os_lib.so';symbols=b/'native-symbols/liblife_os_lib.so';source.parent.mkdir(parents=True,exist_ok=True)
assert symbols.is_file() and not source.exists()
def elf_sections(path):
 d=path.read_bytes();assert d[:6]==b'\x7fELF\x02\x01';assert struct.unpack_from('<H',d,18)[0]==183
 shoff=struct.unpack_from('<Q',d,40)[0];entry,count,names=struct.unpack_from('<HHH',d,58)
 headers=[struct.unpack_from('<IIQQQQIIQQ',d,shoff+i*entry) for i in range(count)]
 nh=headers[names];ns=d[nh[4]:nh[4]+nh[5]];sections={}
 for name,typ,flags,addr,offset,size,link,info,align,entsize in headers:
  if flags&2:
   n=ns[name:ns.find(b'\0',name)].decode();sections[n]={'type':typ,'flags':flags,'address':addr,'size':size,'alignment':align,'entry_size':entsize,'sha256':None if typ==8 else hashlib.sha256(d[offset:offset+size]).hexdigest()}
 return sections
before=elf_sections(symbols)
cmd=['/workspace/a-android-stage-20261202/tools/android-ndk-r30/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-strip','--strip-debug','-o',str(source),str(symbols)]
print(json.dumps({'argv':cmd,'purpose':'remove only nonruntime debug information from new staging copy; retain original symbol library'},indent=2),flush=True)
r=subprocess.run(cmd);assert r.returncode==0
after=elf_sections(source);assert before==after;assert '.dynsym' in after and '.dynstr' in after
h=lambda f:hashlib.file_digest(f.open('rb'),'sha256').hexdigest()
config=json.loads((b/'apk-source/src-tauri/tauri.android-a.conf.json').read_text());(p/'app/tauri.properties').write_text(f'tauri.android.versionCode={config["bundle"]["android"]["versionCode"]}\ntauri.android.versionName={config["version"]}\n')
record={'command':cmd,'exit':r.returncode,'unstripped_path':str(symbols),'unstripped_bytes':symbols.stat().st_size,'unstripped_sha256':h(symbols),'staged_path':str(source),'staged_bytes':source.stat().st_size,'staged_sha256':h(source),'all_allocated_sections_identical':before==after,'dynamic_symbols_and_strings_identical':True,'allocated_sections':after,'version_properties':(p/'app/tauri.properties').read_text()};(b/'evidence/NATIVE_STAGING.json').write_text(json.dumps(record,indent=2)+'\n');print(json.dumps({k:v for k,v in record.items() if k!='allocated_sections'},indent=2))
