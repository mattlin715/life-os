from pathlib import Path
import subprocess,shutil,os,json,time,hashlib,zipfile
b=Path(os.environ['LIFEOS_PROOF_WORK']);src=Path(__file__).resolve().parent;t=Path(os.environ['LIFEOS_ANDROID_STAGE'])/'tools';sdk=t/'android-sdk';bt=sdk/'build-tools/36.0.0';jdk=t/'jdk-21.0.13.1/usr/lib/jvm/java-21-openjdk-amd64';ndk=t/'android-ndk-r30/toolchains/llvm/prebuilt/linux-x86_64/bin'
env={**os.environ,'JAVA_HOME':str(jdk),'PATH':str(jdk/'bin')+':'+os.environ['PATH'],'LIFEOS_REVIEW_KS_PASS':os.environ['LIFEOS_REVIEW_KS_PASS']}
selected=os.environ.get('LIFEOS_PROOF_PACKAGES','proof,runner').split(',');assert set(selected)<= {'proof','runner'} and selected
version=os.environ.get('LIFEOS_PROOF_APK_VERSION','3');assert version.isdigit()
build=b/('apk-build-'+str(time.time_ns()));build.mkdir();records=[]
def run(label,args):
 record={'label':label,'argv':[str(a) for a in args],'cwd':str(build),'started':time.time()};p=b/'logs'/(build.name+'-'+label)
 with p.with_suffix('.stdout').open('wb') as out,p.with_suffix('.stderr').open('wb') as err:r=subprocess.run([str(a) for a in args],cwd=build,env=env,stdout=out,stderr=err)
 record['exit']=r.returncode;record['finished']=time.time();p.with_suffix('.json').write_text(json.dumps(record,indent=2)+'\n');records.append(record)
 print(label,'exit',r.returncode,flush=True)
 if r.returncode:print(p.with_suffix('.stderr').read_text(errors='replace')[-5000:],flush=True);raise SystemExit(r.returncode)
 return p.with_suffix('.stdout').read_text(errors='replace')
proofjava=[p for p in (src/'java/com/lifeos/review/v15/a/b1b2').glob('*.java')]
proofclasses=build/'proof-classes';proofclasses.mkdir()
run('javac-proof',[jdk/'bin/javac','--release','8','-classpath',sdk/'platforms/android-36/android.jar','-d',proofclasses,*proofjava])
runnerclasses=build/'runner-classes';runnerclasses.mkdir()
run('javac-runner',[jdk/'bin/javac','--release','8','-classpath',str(sdk/'platforms/android-36/android.jar')+':'+str(proofclasses),'-d',runnerclasses,*list((src/'java/com/lifeos/review/v15/a/b1b2/runner').glob('*.java'))])
if 'proof' in selected:
 stage=build/'native';stage.mkdir();lib=stage/'liblife_os_lib.so';shutil.copyfile(Path(os.environ['LIFEOS_PROOF_NATIVE_LIBRARY']),lib)
 run('strip-proof',[ndk/'llvm-strip','--strip-debug',lib])
 run('jni-link',[ndk/'aarch64-linux-android24-clang','-shared','-fPIC','-Wl,-z,max-page-size=16384','-Wl,-soname,libproof_jni.so',src/'native/proof_jni.c','-L'+str(stage),'-llife_os_lib','-o',stage/'libproof_jni.so'])
for kind,classes,manifest,name in [('proof',proofclasses,src/'proof-manifest.xml','LifeOS-A-PlatformProof-r'+version+'-arm64.apk'),('runner',runnerclasses,src/'runner-manifest.xml','LifeOS-A-B1B2-Instrumentation-r'+version+'.apk')]:
 if kind not in selected:continue
 jar=build/(kind+'.jar');run('jar-'+kind,[jdk/'bin/jar','cf',jar,'-C',classes,'.'])
 dex=build/(kind+'-dex');dex.mkdir();run('d8-'+kind,[bt/'d8','--lib',sdk/'platforms/android-36/android.jar','--min-api','24','--output',dex,jar])
 unsigned=build/(kind+'-unsigned.apk');run('manifest-'+kind,[bt/'aapt2','link','-o',unsigned,'-I',sdk/'platforms/android-36/android.jar','--manifest',manifest,'--version-code',version,'--version-name','r'+version,'--debug-mode'])
 with zipfile.ZipFile(unsigned,'a') as z:
  for p in dex.glob('*.dex'):z.write(p,p.name,compress_type=zipfile.ZIP_DEFLATED)
  if kind=='proof':
   for p in stage.glob('*.so'):z.write(p,'lib/arm64-v8a/'+p.name,compress_type=zipfile.ZIP_STORED)
 aligned=build/(kind+'-aligned.apk');run('align-'+kind,[bt/'zipalign','-P','16','-f','4',unsigned,aligned])
 dest=b/'artifacts'/name
 if dest.exists():raise SystemExit('refuse artifact overwrite')
 run('sign-'+kind,[bt/'apksigner','sign','--ks',os.environ['LIFEOS_REVIEW_KEYSTORE'],'--ks-key-alias','AndroidDebugKey','--ks-pass','env:LIFEOS_REVIEW_KS_PASS','--key-pass','env:LIFEOS_REVIEW_KS_PASS','--out',dest,aligned])
 verify=run('verify-'+kind,[bt/'apksigner','verify','--verbose','--print-certs',dest]);assert '29820760733987b9805c14c52cceaddc1cf13964f8a82e7a1986afc337fdfd68' in verify
 badging=run('badging-'+kind,[bt/'aapt2','dump','badging',dest]);run('manifest-tree-'+kind,[bt/'aapt2','dump','xmltree',dest,'--file','AndroidManifest.xml']);run('alignment-check-'+kind,[bt/'zipalign','-c','-P','16','-v','4',dest])
 digest=hashlib.sha256(dest.read_bytes()).hexdigest();dest.with_suffix('.apk.sha256').write_text(digest+'  '+name+'\n');print('APK',dest.stat().st_size,digest,name,flush=True)
(b/(build.name+'-COMMANDS.json')).write_text(json.dumps(records,indent=2)+'\n')
(b/(build.name+'-PATH.txt')).write_text(str(build)+'\n')
