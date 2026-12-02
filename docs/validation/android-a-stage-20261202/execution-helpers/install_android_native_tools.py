from pathlib import Path
import hashlib,json,subprocess,tarfile,shutil
b=Path('/workspace/a-android-stage-20261202');e=b/'environment';t=b/'tools';t.mkdir(exist_ok=True)
ndk=e/'android-ndk-r30-linux.zip';meta=json.loads((e/'PACKAGE_AVAILABILITY.json').read_text())['ndk;30.0.16248370']['archives'][0]
def sha(p,alg):
 h=hashlib.new(alg)
 with p.open('rb') as f:
  for x in iter(lambda:f.read(1024*1024),b''):h.update(x)
 return h.hexdigest()
assert ndk.stat().st_size==int(meta['size']) and sha(ndk,'sha1')==meta['checksum']
rs=e/'rust-std-1.96.1-aarch64-linux-android.tar.xz';rm=json.loads((e/'RUST_ANDROID_TARGET.json').read_text());assert sha(rs,'sha256')==rm['xz_hash']
print('verified',json.dumps({'NDK_SHA256':sha(ndk,'sha256'),'rust_std_SHA256':sha(rs,'sha256')}),flush=True)
assert not (t/'android-ndk-r30').exists()
subprocess.run(['unzip','-q',str(ndk),'-d',str(t)],check=True)
print((t/'android-ndk-r30/source.properties').read_text(),flush=True)
assert '30.0.16248370' in (t/'android-ndk-r30/source.properties').read_text()
assert not (t/'rust-1.96.1').exists()
subprocess.run(['cp','-a','--reflink=auto','/workspace/a-f1-native-baseline-20261129/tools/rust-1.96.1',str(t/'rust-1.96.1')],check=True)
with tarfile.open(rs) as ar:ar.extractall(t,filter='data')
package=t/'rust-std-1.96.1-aarch64-linux-android'
subprocess.run(['sh',str(package/'install.sh'),'--prefix='+str(t/'rust-1.96.1'),'--disable-ldconfig'],check=True)
assert (t/'rust-1.96.1/lib/rustlib/aarch64-linux-android/lib').is_dir()
print('isolated tool installations complete',flush=True)
