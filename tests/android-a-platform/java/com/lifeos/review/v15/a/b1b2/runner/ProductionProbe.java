package com.lifeos.review.v15.a.b1b2.runner;

import android.app.*;
import android.content.*;
import android.graphics.Bitmap;
import android.os.*;
import android.system.Os;
import android.view.*;
import android.webkit.WebView;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.*;
import java.util.concurrent.*;
import org.json.*;

/** Acts on the diagnostic WebView through its guarded AClient; does not load a replacement native core. */
public final class ProductionProbe extends Instrumentation {
    // r12 has no runtime switch for the seven already captured groups.
    private static final boolean DELETION_ONLY=true;
    private static final String[] EXPECTED_CASES=DELETION_ONLY ? new String[]{"A-E4-A-E5"} : new String[]{"A-E1","B1-02","A-E2","B1-03-05","B1-03-recreate","B1-06","B1-06-recreate","A-E4-A-E5"};
    private String run,mark; private File base; private volatile Activity current;
    private final JSONArray events=new JSONArray(),cases=new JSONArray();
    private final Set<String> ids=new LinkedHashSet<>(),ops=new LinkedHashSet<>();
    private final Map<String,JSONObject> effects=new LinkedHashMap<>();
    private volatile int destroyed,created,paused,stopped,resumed;
    private Application application; private Application.ActivityLifecycleCallbacks lifecycle;
    private void require(boolean value,String message){if(!value)throw new AssertionError(message);}
    private void write(String name,String text)throws Exception{
        File path=new File(base,name);if(!path.createNewFile())throw new IOException("refuse evidence overwrite: "+name);Os.chmod(path.getPath(),0600);
        try(FileOutputStream f=new FileOutputStream(path)){f.write(text.getBytes(StandardCharsets.UTF_8));f.getFD().sync();}
    }
    private static String sha(byte[] b)throws Exception{byte[] h=MessageDigest.getInstance("SHA-256").digest(b);StringBuilder s=new StringBuilder();for(byte v:h)s.append(String.format("%02x",v));return s.toString();}
    private void event(String tag,Object value){synchronized(events){try{
        JSONObject row=new JSONObject().put("tag",tag).put("uptime_ms",SystemClock.elapsedRealtime()).put("pid",android.os.Process.myPid()).put("value",value);
        events.put(row);
        // Survive loss of this instrumentation process; never recreate a missing
        // tail from the final in-memory LIFECYCLE summary.
        if(base!=null){File trace=new File(base,"CHECKPOINTS.jsonl");try(FileOutputStream f=new FileOutputStream(trace,true)){Os.chmod(trace.getPath(),0600);f.write((row.toString()+"\n").getBytes(StandardCharsets.UTF_8));f.getFD().sync();}}
    }catch(Exception e){throw new RuntimeException(e);}}}
    private WebView find(View v){if(v instanceof WebView)return (WebView)v;if(v instanceof ViewGroup){ViewGroup g=(ViewGroup)v;for(int i=0;i<g.getChildCount();i++){WebView w=find(g.getChildAt(i));if(w!=null)return w;}}return null;}
    private Object eval(String expression)throws Exception{
        final CountDownLatch done=new CountDownLatch(1);final String[] result={null};final Throwable[] error={null};
        runOnMainSync(()->{try{WebView w=find(current.getWindow().getDecorView());if(w==null)throw new IllegalStateException("No target WebView");w.evaluateJavascript("(()=>{try{return JSON.stringify({ok:true,value:("+expression+")})}catch(e){return JSON.stringify({ok:false,error:String(e)})}})()",s->{result[0]=s;done.countDown();});}catch(Throwable e){error[0]=e;done.countDown();}});
        require(done.await(8,TimeUnit.SECONDS),"WebView evaluation timeout");if(error[0]!=null)throw new RuntimeException(error[0]);
        Object outer=new JSONTokener(result[0]).nextValue();require(outer instanceof String,"Unexpected WebView JSON result");JSONObject value=new JSONObject((String)outer);require(value.getBoolean("ok"),value.optString("error"));return value.opt("value");
    }
    private void until(String expression,String why)throws Exception{for(int i=0;i<200;i++){try{if(Boolean.TRUE.equals(eval(expression)))return;}catch(Exception ignored){}Thread.sleep(50);}throw new AssertionError(why);}
    private void click(String label)throws Exception{
        event("ui_click_intent",label);
        until("[...document.querySelectorAll('button')].some(e=>e.textContent.trim()==="+JSONObject.quote(label)+"&&!e.matches(':disabled'))","Control unavailable: "+label);
        Object value=eval("(()=>{const e=[...document.querySelectorAll('button')].find(e=>e.textContent.trim()==="+JSONObject.quote(label)+");if(!e||e.matches(':disabled'))return false;e.click();return true})()");require(Boolean.TRUE.equals(value),"Missing/disabled control: "+label);Thread.sleep(90);
    }
    private void settled()throws Exception{until("!!document.querySelector('nav button')&&!document.querySelector('nav button').disabled","Native UI operation did not settle");}
    private void containsClick(String label)throws Exception{until("[...document.querySelectorAll('button.a-row')].some(e=>e.textContent.includes("+JSONObject.quote(label)+"))","Row not ready");
        Object value=eval("(()=>{const e=[...document.querySelectorAll('button.a-row')].find(e=>e.textContent.includes("+JSONObject.quote(label)+"));if(!e||e.matches(':disabled'))return false;e.click();return true})()");require(Boolean.TRUE.equals(value),"Missing row: "+label);Thread.sleep(100);}
    private void fill(String selector,String text)throws Exception{require(Boolean.TRUE.equals(eval("(()=>{const e=document.querySelector("+JSONObject.quote(selector)+");if(!e||e.matches(':disabled'))return false;const p=e.tagName==='TEXTAREA'?HTMLTextAreaElement.prototype:HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(p,'value').set.call(e,"+JSONObject.quote(text)+");e.dispatchEvent(new Event('input',{bubbles:true}));return true})()")),"Input unavailable");until("document.querySelector("+JSONObject.quote(selector)+").value==="+JSONObject.quote(text),"Draft input mismatch");}
    private String text()throws Exception{return String.valueOf(eval("document.body.innerText"));}
    private void heading(String title)throws Exception{until("!!document.querySelector('h1') && document.querySelector('h1').textContent==="+JSONObject.quote(title),"Heading not reached: "+title);}
    private void attachObserver(boolean readOnly)throws Exception {
        until("!!window.__b1 && typeof window.__b1.attach==='function'","Diagnostic AClient unavailable");
        String token=JSONObject.quote("probe"+System.nanoTime());
        String slot="window.__b1.results["+token+"]";
        String prior=new JSONArray(effects.values()).toString();
        eval("(()=>{window.__b1.attach("+JSONObject.quote(run)+","+prior+","+readOnly+").then(v=>"+slot+"=v,e=>"+slot+"={error:String(e)});return true})()");
        until("!!"+slot,"Read-only observation handshake timed out");
        JSONObject result=(JSONObject)eval(slot);
        event("read_only_handshake",result);
        require(!result.has("error") && result.getBoolean("armed")==!readOnly &&
            result.getInt("protected_count")==15 && result.getJSONObject("ready").getBoolean("synthetic_only") &&
            result.getJSONObject("ready").getString("capability").equals("v15-understanding-a") &&
            result.getJSONObject("ready").getInt("schema_version")==15001,
            "AClient observation or protection failed");
        settled();
    }
    private void gate(String command,String mode)throws Exception{
        eval("(()=>{delete window.__b1.gateResult;window.__b1.gate={command:"+JSONObject.quote(command)+",mode:"+JSONObject.quote(mode)+"};return true})()");
    }
    private void sync()throws Exception{
        Object value=eval("window.__b1.effects");
        require(value instanceof JSONArray,"Diagnostic observer lost");
        JSONArray rows=(JSONArray)value;
        for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i),r=row.getJSONObject("result");String op=r.getString("op_id");ops.add(op);if(!r.isNull("result_id"))ids.add(r.getString("result_id"));effects.put(op,row);}
        write("ledger-"+System.nanoTime()+".json",new JSONObject().put("new_ids",new JSONArray(ids)).put("new_ops",new JSONArray(ops)).put("effects",new JSONArray(effects.values())).toString(2));
    }
    private JSONObject rpc(String command,JSONObject args)throws Exception{
        String token="r"+System.nanoTime();eval("(()=>{window.__b1.rpc("+JSONObject.quote(command)+","+args.toString()+").then(v=>window.__b1.results["+JSONObject.quote(token)+"]={ok:true,value:v},e=>window.__b1.results["+JSONObject.quote(token)+"]={ok:false,error:String(e)});return true})()");
        until("!!window.__b1.results["+JSONObject.quote(token)+"]","Native command did not settle: "+command);
        JSONObject result=(JSONObject)eval("window.__b1.results["+JSONObject.quote(token)+"]");require(result.getBoolean("ok"),"Native refusal: "+result.optString("error"));sync();return result;
    }
    private JSONObject nativeValue(String command,JSONObject args)throws Exception{return rpc(command,args).getJSONObject("value");}
    private JSONObject submit(JSONObject request)throws Exception{JSONObject edit=nativeValue("v15_a_begin_edit",new JSONObject().put("request",request));return nativeValue("v15_a_submit",new JSONObject().put("handle",edit.getString("handle")).put("request",request));}
    private JSONObject lastEffect()throws Exception{sync();require(!effects.isEmpty(),"No actual native effect");JSONObject last=null;for(JSONObject e:effects.values())last=e;return last.getJSONObject("result");}
    private void singleEffect(String label,String kind,String expectedId)throws Exception{
        // The previous UI action may not have crossed an RPC sync boundary.
        // Flush it before measuring the delta, then check both observers independently.
        settled();sync();
        int before=effects.size(), local=((JSONArray)eval("window.__b1.effects")).length();
        Set<String> seen=new HashSet<>(effects.keySet());
        event("before_single_effect",new JSONObject().put("kind",kind).put("java",before).put("renderer",local));
        click(label);
        until("window.__b1.effects.length==="+(local+1),"Expected one renderer effect: "+kind);
        settled();sync();
        require(effects.size()==before+1,"Expected one new native effect");
        JSONObject row=((JSONArray)eval("window.__b1.effects")).getJSONObject(local);
        JSONObject request=row.getJSONObject("request"),result=row.getJSONObject("result");
        require(!seen.contains(result.getString("op_id")) && effects.containsKey(result.getString("op_id")),"Repeated operation");
        if(kind!=null)require(kind.equals(request.getString("kind")),"Wrong effect kind");
        if(expectedId!=null)require(expectedId.equals(request.getString("id")),"Wrong fixture ID");
        event("checked_single_effect",row);
    }
    private void saveUi()throws Exception{saveUi(null,null);}
    private void saveUi(String kind,String id)throws Exception{
        singleEffect("保存",kind,id);
        until("!!document.querySelector('main .a-prose')","Missing rendered detail");
        if(text().contains("查看目前版本，才能編輯"))click("查看目前版本，才能編輯");
    }
    private JSONObject add(JSONObject moment,String role)throws Exception{
        return new JSONObject().put("action","add").put("source",moment.getString("result_id")).put("revision",moment.getString("revision")).put("role",role);
    }
    private void capture(String name)throws Exception{
        write(name+".dom.html",String.valueOf(eval("document.documentElement.outerHTML")));
        write(name+".events.json",String.valueOf(eval("JSON.stringify(window.__b1?window.__b1.calls:[])")));
        Bitmap bitmap=getUiAutomation().takeScreenshot();
        if(bitmap!=null){File path=new File(base,name+".png");require(path.createNewFile(),"Screenshot already exists");try(FileOutputStream f=new FileOutputStream(path)){bitmap.compress(Bitmap.CompressFormat.PNG,100,f);f.getFD().sync();}bitmap.recycle();}else event("screenshot_unavailable",name);
    }
    private void snapshot(String label)throws Exception{
        File root=new File(getTargetContext().getApplicationInfo().dataDir,"v15-a"),dest=new File(base,label);require(dest.mkdir(),"Snapshot exists");JSONObject files=new JSONObject();
        android.system.StructStat rd=Os.lstat(root.getAbsolutePath());require((rd.st_mode&0170000)==0040000&&rd.st_uid==android.os.Process.myUid(),"Unknown A directory identity");
        String[] names=root.list();require(names!=null,"No A root");Arrays.sort(names);require(Arrays.equals(names,new String[]{".v15-a.lock","v15-a-fresh.receipt.json","v15-a-synthetic.db"}),"Unexpected profile sidecar; preserve and stop");
        for(String name:names){File p=new File(root,name);android.system.StructStat st=Os.lstat(p.getAbsolutePath());require((st.st_mode&0170000)==0100000&&st.st_uid==android.os.Process.myUid()&&st.st_nlink==1,"Unknown native file identity");byte[] data=read(p);String digest=sha(data);File target=new File(dest,name);require(target.createNewFile(),"Export exists");try(FileOutputStream f=new FileOutputStream(target)){f.write(data);f.getFD().sync();}require(digest.equals(sha(read(p))),"Profile changed during capture");files.put(name,new JSONObject().put("bytes",data.length).put("sha256",digest).put("dev",st.st_dev).put("inode",st.st_ino).put("uid",st.st_uid).put("mode",st.st_mode).put("nlink",st.st_nlink));}
        write(label+"-FILES.json",files.toString(2));
    }
    private byte[] read(File p)throws Exception{try(FileInputStream in=new FileInputStream(p);ByteArrayOutputStream out=new ByteArrayOutputStream()){byte[] b=new byte[65536];int n;while((n=in.read(b))!=-1)out.write(b,0,n);return out.toByteArray();}}
    private void passed(String id,String detail)throws Exception{cases.put(new JSONObject().put("case",id).put("status","PASS").put("detail",detail));event("case_pass",id);}
    private void openUnderstanding(String body)throws Exception{click("我的理解");heading("我的理解");until("[...document.querySelectorAll('button.a-row')].some(e=>e.textContent.includes("+JSONObject.quote(body)+"))","Understanding row not loaded");containsClick(body);until("!!document.querySelector('main details')","Understanding detail not loaded");}
    private void openMoment(String body)throws Exception{click("回看");heading("回看片刻");until("[...document.querySelectorAll('button.a-row')].some(e=>e.textContent.includes("+JSONObject.quote(body)+"))","Moment row not loaded");containsClick(body);heading("記下的片刻");}
    private void closeOwn(String op)throws Exception{
        settled();
        nativeValueArrayOps();
        require(Boolean.TRUE.equals(eval("(()=>{const i=window.__b1.lastOps.findIndex(o=>o.view.op_id==="+JSONObject.quote(op)+");if(i<0||!window.__b1.owns("+JSONObject.quote(op)+"))return false;const row=document.querySelectorAll('section.a-operation')[i];const b=row&&[...row.querySelectorAll('button')].find(e=>e.textContent.trim()==='我已核對，完成這次確認');if(!b||b.matches(':disabled'))return false;window.__b1.confirm="+JSONObject.quote(op)+";b.click();return true})()")),"Own terminal closure unavailable");
    }
    private void nativeValueArrayOps()throws Exception{rpc("v15_a_operation_list",new JSONObject());}
    private void backgroundReturn(Context c,Intent intent)throws Exception{
        int beforeStop=stopped,beforeResume=resumed;
        event("before_background_home",beforeStop);
        require(getUiAutomation().performGlobalAction(android.accessibilityservice.AccessibilityService.GLOBAL_ACTION_HOME),"HOME action refused");
        for(int i=0;i<100&&stopped==beforeStop;i++)Thread.sleep(50);
        require(stopped>beforeStop,"Actual onStop background checkpoint NOT_HIT");
        event("before_background_return",beforeResume);c.startActivity(intent);
        for(int i=0;i<100&&resumed==beforeResume;i++)Thread.sleep(50);
        require(resumed>beforeResume,"Actual onResume return checkpoint NOT_HIT");
    }
    private void androidBack()throws Exception{
        final JSONObject view=new JSONObject();
        runOnMainSync(()->{try{
            WebView w=find(current.getWindow().getDecorView());
            view.put("webview_present",w!=null);
            if(w!=null){android.webkit.WebBackForwardList h=w.copyBackForwardList();view.put("canGoBack",w.canGoBack()).put("history_size",h.getSize()).put("history_index",h.getCurrentIndex());}
        }catch(Exception e){throw new RuntimeException(e);}});
        view.put("js_history",eval("({length:history.length,state:history.state})"));
        event("native_back_view",view);
        event("before_android_back",new JSONObject().put("activity",String.valueOf(current)).put("finishing",current.isFinishing()));
        sendKeyDownUpSync(KeyEvent.KEYCODE_BACK);
        event("after_android_back",new JSONObject().put("activity",String.valueOf(current)).put("finishing",current.isFinishing()));
    }
    private void recreate()throws Exception{ recreate(false); }
    private void recreate(boolean finalReadOnly)throws Exception{
        sync();
        require(Boolean.TRUE.equals(eval("(()=>{window.__b1.disarm();return true})()")),"Disarm before recreation failed");
        final Activity previous=current;final int oldCreated=created,oldDestroyed=destroyed;
        runOnMainSync(()->previous.recreate());
        for(int i=0;i<250;i++){if(current!=previous&&created>oldCreated&&destroyed>oldDestroyed)break;Thread.sleep(50);}
        require(current!=previous&&created>oldCreated&&destroyed>oldDestroyed,"Activity recreation checkpoint NOT_HIT");
        event("activity_recreated",current.toString());
        until("!!document.querySelector('h1') && !document.body.innerText.includes('正在核對儲存')","Recreated renderer not ready");attachObserver(finalReadOnly);
    }
    @Override public void onCreate(Bundle args){super.onCreate(args);run=args==null?null:args.getString("run");start();}
    @Override public void onStart(){
        Bundle finishResult=new Bundle();String status="FAIL";
        try {
            require(run!=null&&run.matches("[A-Za-z0-9_-]{8,80}"),"Fresh bounded run ID required");mark="b1b2-"+run+"-";
            Context c=getTargetContext();require(c.getPackageName().equals("com.lifeos.review.v15.a"),"Wrong original package");
            File parent=new File(c.getFilesDir(),"b1b2-ui");if(!parent.exists())require(parent.mkdir(),"UI evidence parent");Os.chmod(parent.getPath(),0700);base=new File(parent,run);require(base.mkdir(),"Existing UI run; never rerun");Os.chmod(base.getPath(),0700);
            application=(Application)c.getApplicationContext();
            lifecycle=new Application.ActivityLifecycleCallbacks(){
                public void onActivityCreated(Activity a,Bundle b){current=a;created++;event("onCreate",a.toString());}
                public void onActivityResumed(Activity a){current=a;resumed++;event("onResume",a.toString());}
                public void onActivityPaused(Activity a){paused++;event("onPause",a.toString());}
                public void onActivityStopped(Activity a){stopped++;event("onStop",a.toString());}
                public void onActivityDestroyed(Activity a){destroyed++;event("onDestroy",a+" changingConfigurations="+a.isChangingConfigurations()+" finishing="+a.isFinishing());}
                public void onActivityStarted(Activity a){} public void onActivitySaveInstanceState(Activity a,Bundle b){event("onSaveInstanceState",a.toString());}
            };application.registerActivityLifecycleCallbacks(lifecycle);
            Intent intent=new Intent();intent.setClassName(c.getPackageName(),c.getPackageName()+".MainActivity");intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);current=startActivitySync(intent);waitForIdleSync();
            until("!!document.querySelector('h1') && document.body.innerText.includes('今天，想記下什麼')","Original renderer not usable");attachObserver(false);snapshot("before-ui");
            write("PROCESS.json",new JSONObject().put("pid",android.os.Process.myPid()).put("uid",android.os.Process.myUid()).put("stat",new String(read(new File("/proc/self/stat")),StandardCharsets.UTF_8)).toString(2));
            require(sha(read(new File(base,"before-ui/v15-a-synthetic.db"))).equals("3af3438644aa048ebdc09d56e45852c989411a8a71cada1f0887f83c72f81f74"),"Protected DB changed before UI");
            event("same-process-observer",new JSONObject().put("pid",android.os.Process.myPid()).put("uid",android.os.Process.myUid()));capture("00-start");
            // B1-01 is retained on 0.3.11/r10. Start fresh IDs for the eight remaining groups.
            // A-E1: genuine page input/save, nullable title, exact native revisions.
            String mBody=mark+"source",uBody=mark+"understanding";
            String mid,mr,uid,standaloneId;
            if(DELETION_ONLY){
                click("確認保存結果（15）");heading("確認保存結果");
                until("[...document.querySelectorAll('section.a-operation h2')].filter(e=>e.textContent==='已保存，之後已有新版').length===4","Protected superseded labels missing");
                capture("00b-receipt-labels");
                // Create only the new inputs for the deletion scenario via guarded AClient.
                JSONObject source=submit(new JSONObject().put("kind","moment_create").put("content",mBody));
                mid=source.getString("result_id");mr=source.getString("revision");
                JSONObject understanding=submit(new JSONObject().put("kind","u_create").put("body",uBody).put("title",JSONObject.NULL)
                    .put("sources",new JSONArray().put(add(source,"start"))));
                uid=understanding.getString("result_id");
                String initial=understanding.getString("revision");
                JSONObject later=submit(new JSONObject().put("kind","moment_create_linked").put("understanding",uid).put("expected",initial).put("content",mark+"later"));
                submit(new JSONObject().put("kind","u_revise").put("id",uid).put("expected",initial).put("title",JSONObject.NULL).put("body",uBody+"-v2")
                    .put("sources",new JSONArray().put(new JSONObject().put("action","keep").put("ordinal",1)).put(add(later,"later"))));
                standaloneId=submit(new JSONObject().put("kind","moment_create").put("content",mark+"standalone")).getString("result_id");
                require(effects.size()==5 && ids.size()==4,"New fixture ledger mismatch");
                snapshot("new-deletion-fixture");
            }else{
            click("記下片刻");fill("#a-body",mBody);saveUi();JSONObject m=lastEffect();mid=m.getString("result_id");mr=m.getString("revision");
            click("寫下我的理解");fill("#a-body",uBody);saveUi();JSONObject u=lastEffect();uid=u.getString("result_id");String ur1=u.getString("revision");
            JSONObject first=nativeValue("v15_a_understanding_get",new JSONObject().put("id",uid).put("revision",ur1));require(first.isNull("title")&&first.getInt("seq")==1,"Nullable title or revision1 mismatch");
            click("修訂我的理解");fill("#a-body",uBody+"-v2");saveUi();JSONObject u2=lastEffect();String ur2=u2.getString("revision");
            require(nativeValue("v15_a_understanding_get",new JSONObject().put("id",uid).put("revision",ur1)).getString("body").equals(uBody),"Old revision changed");snapshot("after-AE1");require(first.getJSONArray("refs").length()==1 && first.getJSONArray("refs").getJSONObject(0).getString("source").equals(mid) &&
                first.getJSONArray("refs").getJSONObject(0).getString("revision").equals(mr),"Exact initial source mismatch");
            passed("A-E1","Null title, two exact native versions; rendered detail and list; DB bytes for author/source analysis");
            recreate();capture("01-recreated");openUnderstanding(uBody);require(text().contains(uBody+"-v2"),"Saved content lost on Activity recreate");passed("B1-02","Actual onDestroy/onCreate and different Activity object; saved readback");
            // A-E2: preserve link intent on return; explicit standalone and linked saves.
            click("新增後來的片刻");fill("#a-body",mark+"standalone");click("先放著，回到今天");click("繼續未保存的草稿");heading("後來，發生了什麼？");click("改為單獨保存片刻");saveUi();JSONObject standalone=lastEffect();standaloneId=standalone.getString("result_id");
            JSONObject sm=nativeValue("v15_a_moment_get",new JSONObject().put("id",standaloneId));require(sm.getJSONArray("links").length()==0,"Standalone silently linked");
            openUnderstanding(uBody);click("新增後來的片刻");fill("#a-body",mark+"later");saveUi();JSONObject later=lastEffect();String laterId=later.getString("result_id");
            JSONObject unchanged=nativeValue("v15_a_understanding_get",new JSONObject().put("id",uid));require(unchanged.getString("revision").equals(ur2)&&unchanged.getJSONArray("refs").length()==1,"Link silently revised understanding");
            JSONObject lm=nativeValue("v15_a_moment_get",new JSONObject().put("id",laterId));require(lm.getJSONArray("links").getJSONObject(0).getString("revision").equals(ur2),"Followup exact version mismatch");
            openUnderstanding(uBody);click("修訂我的理解");
            require(Boolean.TRUE.equals(eval("(()=>{const label=[...document.querySelectorAll('label.a-choice')].find(e=>e.textContent.includes("+JSONObject.quote(mark+"later")+"));if(!label)return false;label.querySelector('input[type=checkbox]').click();return true})()")),"Later-source checkbox missing");
            saveUi();JSONObject u3=lastEffect();require(nativeValue("v15_a_understanding_get",new JSONObject().put("id",uid)).getJSONArray("refs").length()==2,"Explicit revision missing later source");snapshot("after-AE2");passed("A-E2","Return intent, standalone without link, linked exact version, explicit revision adds source");
            // B1 delivery fault: actual commit is held before application consumer receives it.
            int callsBeforeHold=((Number)eval("window.__b1.calls.filter(x=>x.command==='v15_a_submit' && x.phase==='call').length")).intValue();
            click("Life OS");click("記下片刻");fill("#a-body",mark+"lost-save-reply");gate("v15_a_submit","holdAfter");click("保存");until("!!window.__b1.gateResult","Native COMMIT reply checkpoint NOT_HIT");sync();
            require(Boolean.TRUE.equals(eval("document.querySelector('#a-body').matches(':disabled')")),"In-flight editor not locked");backgroundReturn(c,intent);androidBack();
            until("document.body.innerText.includes('已送出的保存仍可能完成') && !document.querySelector('#a-body')","Back while saving not observed");
            capture("02-save-waiter-left");
            eval("(()=>{window.__b1.release();return true})()");Thread.sleep(500);sync();
            require(Boolean.TRUE.equals(eval("window.__b1.effects.filter(e=>e.request.content==="+JSONObject.quote(mark+"lost-save-reply")+").length===1")),"Held native save duplicated");require(Boolean.TRUE.equals(eval("window.__b1.calls.filter(x=>x.command==='v15_a_submit' && x.phase==='call').length==="+(callsBeforeHold+1))),"Unexpected number of submit calls during hold");
            passed("B1-03-05","One actual native committed effect; Back during held reply; no second submit");
            // Actual Activity recreation destroys the held renderer waiter after COMMIT.
            click("Life OS");click("記下片刻");fill("#a-body",mark+"recreated-save-reply");gate("v15_a_submit","holdAfter");click("保存");until("!!window.__b1.gateResult","Recreate save checkpoint NOT_HIT");sync();JSONObject recreatedSaved=lastEffect();capture("02b-before-recreate");recreate();
            require(nativeValue("v15_a_operation_status",new JSONObject().put("opId",recreatedSaved.getString("op_id"))).getString("state").equals("committed_current"),"Recreated waiter lost durable receipt");
            require(nativeValue("v15_a_moment_get",new JSONObject().put("id",recreatedSaved.getString("result_id"))).getString("content").equals(mark+"recreated-save-reply"),"Recreated waiter lost committed content");
            passed("B1-03-recreate","Actual Activity destroyed with committed reply held; receipt and exact content queried without replay");
            // Terminal closure: refuse before native, then discard true committed reply.
            click("Life OS");click("確認保存結果（"+((JSONArray)rpc("v15_a_operation_list",new JSONObject()).get("value")).length()+"）");
            heading("確認保存結果");JSONObject latest=lastEffect();String closeOp=latest.getString("op_id");
            until("window.__b1.lastOps.length>0","Operation rows unavailable");require(Boolean.TRUE.equals(eval("window.__b1.lastOps.some(o=>o.view.op_id==="+JSONObject.quote(closeOp)+")")),"Our terminal receipt missing");
            gate("v15_a_acknowledge_operation","rejectBefore");closeOwn(closeOp);until("document.body.innerText.includes('結案待確認')","Close refusal falsely succeeded");
            require(nativeValue("v15_a_operation_status",new JSONObject().put("opId",closeOp)).getString("state").startsWith("committed_"),"Refused close removed receipt");
            gate("v15_a_acknowledge_operation","rejectAfter");closeOwn(closeOp);until("!!window.__b1.gateResult && document.body.innerText.includes('結案待確認')","Lost closure reply did not settle");settled();require(nativeValue("v15_a_operation_status",new JSONObject().put("opId",closeOp)).getString("state").equals("not_found"),"Actual committed closure not observed");
            require(text().contains("結案待確認"),"Lost close reply falsely reported success");click("查回結案狀態");until("document.body.innerText.includes('已查不到這筆確認紀錄')","Terminal not_found meaning missing");
            require(nativeValue("v15_a_moment_get",new JSONObject().put("id",latest.getString("result_id"))).getString("content").equals(mark+"recreated-save-reply"),"Closure lost business content");capture("03-terminal");passed("B1-06","Before-native refusal / real committed close reply lost / not_found / business retained");
            // Activity dies while a real receipt DELETE has committed but its reply is held.
            gate("v15_a_acknowledge_operation","holdAfter");closeOwn(m.getString("op_id"));until("!!window.__b1.gateResult","Closure COMMIT checkpoint NOT_HIT");capture("03b-close-before-recreate");recreate();
            require(nativeValue("v15_a_operation_status",new JSONObject().put("opId",m.getString("op_id"))).getString("state").equals("not_found"),"Closed receipt recreated after Activity rebuild");
            require(nativeValue("v15_a_moment_get",new JSONObject().put("id",mid)).getString("content").equals(mBody),"Closure recreation lost original save");
            passed("B1-06-recreate","Activity destroyed with actual committed closure reply held; not_found is distinct from business save and no receipt rebuilt");
            }
            // A-E4: actual UI stale preview and deletion, only registered new IDs.
            openMoment(mBody);click("更正片刻");fill("#a-body",mBody+"-corrected");saveUi("moment_correct",mid);JSONObject corrected=lastEffect();
            JSONObject ur=nativeValue("v15_a_understanding_get",new JSONObject().put("id",uid));require(ur.getJSONArray("refs").getJSONObject(0).getString("revision").equals(mr),"Correction rebound old reference");snapshot("before-stale-delete");
            click("刪除片刻…");heading("先確認刪除影響");capture("04-preview");
            JSONArray keep=new JSONArray().put(new JSONObject().put("action","keep").put("ordinal",1)).put(new JSONObject().put("action","keep").put("ordinal",2));
            submit(new JSONObject().put("kind","u_revise").put("id",uid).put("expected",ur.getString("revision")).put("title",JSONObject.NULL).put("body",uBody+"-v4").put("sources",keep));
            JSONArray priorOps=(JSONArray)rpc("v15_a_operation_list",new JSONObject()).get("value");
            click("確認刪除");settled();
            until("window.__b1.calls.some(x=>x.command==='v15_a_submit' && x.phase==='native_error' && x.error==='a_stale_preview')","Stale preview was not rejected by native");
            require(nativeValue("v15_a_moment_get",new JSONObject().put("id",mid)).getString("revision").equals(corrected.getString("revision")),"Stale preview deleted source");JSONArray afterOps=(JSONArray)rpc("v15_a_operation_list",new JSONObject()).get("value");
            Set<String> previousOps=new HashSet<>();
            for(int i=0;i<priorOps.length();i++)previousOps.add(priorOps.getJSONObject(i).getJSONObject("view").getString("op_id"));
            int refused=0;
            for(int i=0;i<afterOps.length();i++){
                JSONObject record=afterOps.getJSONObject(i),view=record.getJSONObject("view");
                if(previousOps.contains(view.getString("op_id")))continue;
                require("moment_delete".equals(record.getString("kind")) && "not_applied".equals(view.getString("state")),"Unexpected stale operation");
                event("stale_refusal_readback",view);refused++;
            }
            require(refused==1 && afterOps.length()==priorOps.length()+1,"Stale operation could not be reconciled");
            snapshot("after-stale-delete");
            click("我已檢查已存內容，另開新操作");
            openMoment(mBody+"-corrected");click("刪除片刻…");capture("04b-repreview");click("取消，不刪除");settled();
            until("window.__b1.calls.some(x=>x.command==='v15_a_abandon_edit' && x.phase==='native_reply')","Abandon did not reach native");
            require(nativeValue("v15_a_moment_get",new JSONObject().put("id",mid)).getString("revision").equals(corrected.getString("revision")),"Cancel changed source");
            openMoment(mBody+"-corrected");click("刪除片刻…");singleEffect("確認刪除","moment_delete",mid);
            JSONObject retained=nativeValue("v15_a_understanding_get",new JSONObject().put("id",uid));require(retained.getJSONArray("refs").getJSONObject(0).getString("state").equals("removed"),"Deleted source not removed");require(retained.getString("body").equals(uBody+"-v4"),"Deleted user's own words");snapshot("after-first-source-delete");
            String laterToDelete=retained.getJSONArray("refs").getJSONObject(1).getString("source");
            require(nativeValue("v15_a_moment_get",new JSONObject().put("id",laterToDelete)).getString("content").equals(mark+"later"),"Remaining source lost");
            openMoment(mark+"later");click("刪除片刻…");capture("04c-last-source");singleEffect("確認刪除","moment_delete",laterToDelete);
            snapshot("after-last-source-delete");openUnderstanding(uBody);click("修訂我的理解");fill("#a-body",uBody+"-all-removed-edit");saveUi("u_revise",uid);
            JSONObject all=nativeValue("v15_a_understanding_get",new JSONObject().put("id",uid));require(all.getJSONArray("refs").getJSONObject(0).getString("state").equals("removed")&&all.getJSONArray("refs").getJSONObject(1).getString("state").equals("removed"),"All-removed revision mismatch");
            require(all.getString("body").equals(uBody+"-all-removed-edit"),"All removed body mismatch");
            snapshot("after-all-removed-edit");
            click("刪除這份理解…");heading("先確認刪除影響");capture("04d-understanding-preview");
            singleEffect("確認刪除","u_delete",uid);snapshot("before-final-recreation");recreate(true);
            click("我的理解");heading("我的理解");settled();
            require(Boolean.TRUE.equals(eval("!window.__b1.lastOps.some(o=>o.view.result_id==="+JSONObject.quote(uid)+")")),"Deletion retained result ID");
            require(!text().contains(uBody+"-all-removed-edit"),"Deleted understanding reappeared after recreation");require(nativeValue("v15_a_moment_get",new JSONObject().put("id",standaloneId)).getString("content").equals(mark+"standalone"),"Understanding deletion removed another moment");
            capture("05-after-deletion");passed("A-E4-A-E5","Correct/no rebind, stale re-preview, cancel, remove both sources, all-removed edit, delete understanding, Activity no resurrection");
            snapshot("after-ui");sync();event("same-process-end",new JSONObject().put("pid",android.os.Process.myPid()).put("uid",android.os.Process.myUid()));
            require(cases.length()==EXPECTED_CASES.length,"Missing/zero UI case groups");
            for(int i=0;i<EXPECTED_CASES.length;i++)require(EXPECTED_CASES[i].equals(cases.getJSONObject(i).getString("case")),"Unexpected UI case order/name");
            status="PASS";
        }catch(Throwable e){event("FAIL",android.util.Log.getStackTraceString(e));try{if(base!=null){capture("failure");sync();snapshot("failure-profile");}}catch(Throwable capture){event("capture_failure",capture.toString());}}
        finally {
            try{if(base!=null){write("LIFECYCLE.json",events.toString(2));write("UI_SUITE.json",new JSONObject().put("status",status).put("cases",cases).put("new_ids",new JSONArray(ids)).put("new_ops",new JSONArray(ops)).put("scope","Diagnostic AClient / real IPC WebView plus explicitly injected delivery faults; no replacement native store").toString(2));finishResult.putString("base",base.getAbsolutePath());}}catch(Throwable e){finishResult.putString("evidence_error",e.toString());}
            try{if(application!=null&&lifecycle!=null)application.unregisterActivityLifecycleCallbacks(lifecycle);}catch(Throwable e){finishResult.putString("observer_cleanup_error",e.toString());}
            try{if(base!=null)eval("(()=>{const b=window.__b1;if(b){b.disarm()}return true})()");}catch(Throwable e){status="FAIL";finishResult.putString("hook_cleanup_error",e.toString());}
            finishResult.putInt("cases",cases.length());finishResult.putString("status",status);finish(status.equals("PASS")?Activity.RESULT_OK:Activity.RESULT_CANCELED,finishResult);
        }
    }
}
