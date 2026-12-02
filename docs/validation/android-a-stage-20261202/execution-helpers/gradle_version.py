from pathlib import Path
import os,subprocess,urllib.parse,json
b=Path('/workspace/a-android-stage-20261202');project=b/'apk-source/src-tauri/gen/android';jdk=b/'tools/jdk-21.0.13.1/usr/lib/jvm/java-21-openjdk-amd64';g=b/'gradle-user-home';g.mkdir(exist_ok=True)
proxy=urllib.parse.urlsplit(os.environ.get('HTTPS_PROXY',os.environ.get('https_proxy','')))
if proxy.hostname and not proxy.username and not proxy.password:
 (g/'gradle.properties').write_text('systemProp.https.proxyHost='+proxy.hostname+'\nsystemProp.https.proxyPort='+str(proxy.port or 80)+'\nsystemProp.http.proxyHost='+proxy.hostname+'\nsystemProp.http.proxyPort='+str(proxy.port or 80)+'\nsystemProp.http.nonProxyHosts=localhost|127.*\norg.gradle.jvmargs=-Xmx1536m -Dfile.encoding=UTF-8\n')
env={**os.environ,'JAVA_HOME':str(jdk),'GRADLE_USER_HOME':str(g),'JAVA_TOOL_OPTIONS':'-Djava.util.prefs.userRoot='+str(b/'java-prefs')};a=[str(project/'gradlew'),'--version','--no-daemon'];print(json.dumps({'argv':a,'cwd':str(project),'JAVA_HOME':str(jdk),'GRADLE_USER_HOME':str(g),'proxy_standard_properties':bool(proxy.hostname and not proxy.username and not proxy.password)},indent=2),flush=True);r=subprocess.run(a,cwd=project,env=env);raise SystemExit(r.returncode)
