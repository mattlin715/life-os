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

/** Acts on the unmodified target WebView; does not load a replacement native core. */
public final class ProductionProbe extends Instrumentation {
    private static final String[] EXPECTED_CASES={"B1-01","A-E1","B1-02","A-E2","B1-03-05","B1-03-recreate","B1-06","B1-06-recreate","A-E4-A-E5"};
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
    private void containsClick(String label)throws Exception{Object value=eval("(()=>{const e=[...document.querySelectorAll('button.a-row')].find(e=>e.textContent.includes("+JSONObject.quote(label)+"));if(!e||e.matches(':disabled'))return false;e.click();return true})()");require(Boolean.TRUE.equals(value),"Missing row: "+label);Thread.sleep(100);}
    private void fill(String selector,String text)throws Exception{require(Boolean.TRUE.equals(eval("(()=>{const e=document.querySelector("+JSONObject.quote(selector)+");if(!e||e.matches(':disabled'))return false;const p=e.tagName==='TEXTAREA'?HTMLTextAreaElement.prototype:HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(p,'value').set.call(e,"+JSONObject.quote(text)+");e.dispatchEvent(new Event('input',{bubbles:true}));return true})()")),"Input unavailable");Thread.sleep(100);}
    private String text()throws Exception{return String.valueOf(eval("document.body.innerText"));}
    private void heading(String title)throws Exception{until("!!document.querySelector('h1') && document.querySelector('h1').textContent==="+JSONObject.quote(title),"Heading not reached: "+title);}
    private void installHooks()throws Exception{
        until("!!window.__TAURI_INTERNALS__ && typeof window.__TAURI_INTERNALS__.invoke==='function'","Real Tauri invoke unavailable");
        String js="(()=>{const api=window.__TAURI_INTERNALS__;if(window.__b1)return api.invoke===window.__b1.observer;const descriptor=Object.getOwnPropertyDescriptor(api,'invoke');if(!descriptor||!descriptor.writable||typeof descriptor.value!=='function')return false;const original=descriptor.value;const b={calls:[],effects:[],results:{},ids:new Set("+new JSONArray(ids).toString()+"),ops:new Set("+new JSONArray(ops).toString()+"),handles:new Set(),gate:null,lastOps:[],original:original};const observer=function(c,a){a=a||{};const r=a.request;if(c==='v15_a_begin_edit'||c==='v15_a_submit'){if(r.id&&!b.ids.has(r.id)||r.understanding&&!b.ids.has(r.understanding)||(r.sources||[]).some(s=>s.source&&!b.ids.has(s.source))||(!r.id&&r.content&&!r.content.startsWith("+JSONObject.quote(mark)+"))||(!r.id&&r.body&&!r.body.startsWith("+JSONObject.quote(mark)+")))return Promise.reject('proof_guard_existing_record');if(c==='v15_a_submit'&&!b.handles.has(a.handle))return Promise.reject('proof_guard_unknown_handle')}if((c==='v15_a_acknowledge_operation'||c==='v15_a_resolve_pending')&&!b.ops.has(a.opId))return Promise.reject('proof_guard_existing_operation');b.calls.push({command:c,args:a,phase:'call'});const gate=b.gate;if(gate&&gate.command===c&&gate.mode==='rejectBefore'){b.gate=null;b.calls.push({command:c,phase:'delivery_refused_before_native'});return Promise.reject('proof_delivery_refused_before_native')}return original.call(this,c,a).then(v=>{b.calls.push({command:c,phase:'native_reply',value:v});if(c==='v15_a_begin_edit')b.handles.add(v.handle);if(c==='v15_a_operation_list')b.lastOps=v;if(c==='v15_a_submit'){b.ops.add(v.op_id);if(v.result_id)b.ids.add(v.result_id);b.effects.push({request:r,result:v})}if(gate&&gate.command===c){b.gate=null;b.gateResult=v;if(gate.mode==='rejectAfter')throw new Error('proof_reply_lost_after_native');if(gate.mode==='holdAfter')return new Promise((resolve,reject)=>{b.release=()=>resolve(v)})}return v},e=>{b.calls.push({command:c,phase:'native_error',error:String(e)});throw e})};api.invoke=observer;if(api.invoke!==observer)return false;b.observer=observer;window.__b1=b;return true})()";
        require(Boolean.TRUE.equals(eval(js)),
            "Test observer unsupported: invoke is sealed or attachment could not be verified");
    }
    private void gate(String command,String mode)throws Exception{
        eval("(()=>{delete window.__b1.gateResult;window.__b1.gate={command:"+JSONObject.quote(command)+",mode:"+JSONObject.quote(mode)+"};return true})()");
    }
    private void sync()throws Exception{
        Object value=eval("window.__b1?window.__b1.effects:[]");if(!(value instanceof JSONArray))return;
        JSONArray rows=(JSONArray)value;
        for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i),r=row.getJSONObject("result");String op=r.getString("op_id");ops.add(op);if(!r.isNull("result_id"))ids.add(r.getString("result_id"));effects.put(op,row);}
        write("ledger-"+System.nanoTime()+".json",new JSONObject().put("new_ids",new JSONArray(ids)).put("new_ops",new JSONArray(ops)).put("effects",new JSONArray(effects.values())).toString(2));
    }
    private JSONObject rpc(String command,JSONObject args)throws Exception{
        String token="r"+System.nanoTime();eval("(()=>{window.__TAURI_INTERNALS__.invoke("+JSONObject.quote(command)+","+args.toString()+").then(v=>window.__b1.results["+JSONObject.quote(token)+"]={ok:true,value:v},e=>window.__b1.results["+JSONObject.quote(token)+"]={ok:false,error:String(e)});return true})()");
        until("!!window.__b1.results["+JSONObject.quote(token)+"]","Native command did not settle: "+command);
        JSONObject result=(JSONObject)eval("window.__b1.results["+JSONObject.quote(token)+"]");require(result.getBoolean("ok"),"Native refusal: "+result.optString("error"));sync();return result;
    }
    private JSONObject nativeValue(String command,JSONObject args)throws Exception{return rpc(command,args).getJSONObject("value");}
    private JSONObject submit(JSONObject request)throws Exception{JSONObject edit=nativeValue("v15_a_begin_edit",new JSONObject().put("request",request));return nativeValue("v15_a_submit",new JSONObject().put("handle",edit.getString("handle")).put("request",request));}
    private JSONObject lastEffect()throws Exception{sync();require(!effects.isEmpty(),"No actual native effect");JSONObject last=null;for(JSONObject e:effects.values())last=e;return last.getJSONObject("result");}
    private void saveUi()throws Exception{int before=effects.size();click("保存");until("window.__b1.effects.length>0 && !document.querySelector('.a-draft-controls')","Save did not leave editor");sync();require(effects.size()==before+1,"Expected one new native effect");if(text().contains("查看目前版本，才能編輯"))click("查看目前版本，才能編輯");}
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
        nativeValueArrayOps();
        require(Boolean.TRUE.equals(eval("(()=>{const i=window.__b1.lastOps.findIndex(o=>o.view.op_id==="+JSONObject.quote(op)+");if(i<0||!window.__b1.ops.has("+JSONObject.quote(op)+"))return false;const row=document.querySelectorAll('section.a-operation')[i];const b=row&&[...row.querySelectorAll('button')].find(e=>e.textContent.trim()==='我已核對，完成這次確認');if(!b||b.matches(':disabled'))return false;b.click();return true})()")),"Own terminal closure unavailable");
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
    private void recreate()throws Exception{
        final Activity previous=current;final int oldCreated=created,oldDestroyed=destroyed;
        runOnMainSync(()->previous.recreate());
        for(int i=0;i<250;i++){if(current!=previous&&created>oldCreated&&destroyed>oldDestroyed)break;Thread.sleep(50);}
        require(current!=previous&&created>oldCreated&&destroyed>oldDestroyed,"Activity recreation checkpoint NOT_HIT");
        until("!!document.querySelector('h1') && !document.body.innerText.includes('正在核對儲存')","Recreated renderer not ready");installHooks();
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
            until("!!document.querySelector('h1') && document.body.innerText.includes('今天，想記下什麼')","Original renderer not usable");installHooks();snapshot("before-ui");
            write("PROCESS.json",new JSONObject().put("pid",android.os.Process.myPid()).put("uid",android.os.Process.myUid()).put("stat",new String(read(new File("/proc/self/stat")),StandardCharsets.UTF_8)).toString(2));
            event("same-process-observer",new JSONObject().put("pid",android.os.Process.myPid()).put("uid",android.os.Process.myUid()));capture("00-start");
            // Exercise the real Activity's root-background branch, not only
            // the host JS signal. No draft or business mutation exists yet.
            require(((JSONObject)eval("history.state")).getInt("__lifeosADepth")==0,"Initial UI history is not rooted");
            final Activity rootActivity=current;final int rootStopped=stopped,rootResumed=resumed;
            androidBack();
            for(int i=0;i<100&&stopped==rootStopped;i++)Thread.sleep(50);
            require(stopped>rootStopped&&current==rootActivity&&!current.isFinishing()&&!current.isDestroyed(),"Root Back did not background the same live Activity");
            c.startActivity(intent);
            for(int i=0;i<100&&resumed==rootResumed;i++)Thread.sleep(50);
            require(resumed>rootResumed&&current==rootActivity&&!current.isFinishing(),"Root Back return changed/destroyed Activity");
            settled();snapshot("after-root-back");event("root-background-return-confirmed",current.toString());
            // B1-01: actual Home/Back and same-live-view draft, without submitting.
            click("記下片刻");fill("#a-body",mark+"unsaved");
            backgroundReturn(c,intent);require(String.valueOf(eval("document.querySelector('#a-body')&&document.querySelector('#a-body').value")).equals(mark+"unsaved"),"Live view draft did not remain");
            androidBack();Thread.sleep(300);click("繼續未保存的草稿");require(String.valueOf(eval("document.querySelector('#a-body').value")).equals(mark+"unsaved"),"Back lost live draft");click("放下這份草稿");heading("今天，想記下什麼？");passed("B1-01","Root Back background/return and same Activity; Home/Back/live draft/explicit abandon, no business submit");
            // A-E1: genuine page input/save, nullable title, exact native revisions.
            String mBody=mark+"source",uBody=mark+"understanding";
            click("記下片刻");fill("#a-body",mBody);saveUi();JSONObject m=lastEffect();String mid=m.getString("result_id"),mr=m.getString("revision");
            click("寫下我的理解");fill("#a-body",uBody);saveUi();JSONObject u=lastEffect();String uid=u.getString("result_id"),ur1=u.getString("revision");
            JSONObject first=nativeValue("v15_a_understanding_get",new JSONObject().put("id",uid).put("revision",ur1));require(first.isNull("title")&&first.getInt("seq")==1,"Nullable title or revision1 mismatch");
            click("修訂我的理解");fill("#a-body",uBody+"-v2");saveUi();JSONObject u2=lastEffect();String ur2=u2.getString("revision");
            require(nativeValue("v15_a_understanding_get",new JSONObject().put("id",uid).put("revision",ur1)).getString("body").equals(uBody),"Old revision changed");snapshot("after-AE1");passed("A-E1","Null title, two exact native versions; rendered detail and list; DB bytes for author/source analysis");
            recreate();capture("01-recreated");openUnderstanding(uBody);require(text().contains(uBody+"-v2"),"Saved content lost on Activity recreate");passed("B1-02","Actual onDestroy/onCreate and different Activity object; saved readback");
            // A-E2: preserve link intent on return; explicit standalone and linked saves.
            click("新增後來的片刻");fill("#a-body",mark+"standalone");click("先放著，回到今天");click("繼續未保存的草稿");heading("後來，發生了什麼？");click("改為單獨保存片刻");saveUi();JSONObject standalone=lastEffect();String standaloneId=standalone.getString("result_id");
            JSONObject sm=nativeValue("v15_a_moment_get",new JSONObject().put("id",standaloneId));require(sm.getJSONArray("links").length()==0,"Standalone silently linked");
            openUnderstanding(uBody);click("新增後來的片刻");fill("#a-body",mark+"later");saveUi();JSONObject later=lastEffect();String laterId=later.getString("result_id");
            JSONObject unchanged=nativeValue("v15_a_understanding_get",new JSONObject().put("id",uid));require(unchanged.getString("revision").equals(ur2)&&unchanged.getJSONArray("refs").length()==1,"Link silently revised understanding");
            JSONObject lm=nativeValue("v15_a_moment_get",new JSONObject().put("id",laterId));require(lm.getJSONArray("links").getJSONObject(0).getString("revision").equals(ur2),"Followup exact version mismatch");
            openUnderstanding(uBody);click("修訂我的理解");
            require(Boolean.TRUE.equals(eval("(()=>{const label=[...document.querySelectorAll('label.a-choice')].find(e=>e.textContent.includes("+JSONObject.quote(mark+"later")+"));if(!label)return false;label.querySelector('input[type=checkbox]').click();return true})()")),"Later-source checkbox missing");
            saveUi();JSONObject u3=lastEffect();require(nativeValue("v15_a_understanding_get",new JSONObject().put("id",uid)).getJSONArray("refs").length()==2,"Explicit revision missing later source");snapshot("after-AE2");passed("A-E2","Return intent, standalone without link, linked exact version, explicit revision adds source");
            // B1 delivery fault: actual commit is held before application consumer receives it.
            click("Life OS");click("記下片刻");fill("#a-body",mark+"lost-save-reply");gate("v15_a_submit","holdAfter");click("保存");until("!!window.__b1.gateResult","Native COMMIT reply checkpoint NOT_HIT");sync();
            require(Boolean.TRUE.equals(eval("document.querySelector('#a-body').matches(':disabled')")),"In-flight editor not locked");backgroundReturn(c,intent);androidBack();Thread.sleep(200);capture("02-save-waiter-left");
            eval("(()=>{window.__b1.release();return true})()");Thread.sleep(500);sync();
            require(Boolean.TRUE.equals(eval("window.__b1.effects.filter(e=>e.request.content==="+JSONObject.quote(mark+"lost-save-reply")+").length===1")),"Held native save duplicated");passed("B1-03-05","One actual native committed effect; Back during held reply; no second submit");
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
            // A-E4: actual UI stale preview and deletion, only registered new IDs.
            openMoment(mBody);click("更正片刻");fill("#a-body",mBody+"-corrected");saveUi();JSONObject corrected=lastEffect();
            JSONObject ur=nativeValue("v15_a_understanding_get",new JSONObject().put("id",uid));require(ur.getJSONArray("refs").getJSONObject(0).getString("revision").equals(mr),"Correction rebound old reference");snapshot("before-stale-delete");
            click("刪除片刻…");heading("先確認刪除影響");capture("04-preview");
            JSONArray keep=new JSONArray().put(new JSONObject().put("action","keep").put("ordinal",1)).put(new JSONObject().put("action","keep").put("ordinal",2));
            submit(new JSONObject().put("kind","u_revise").put("id",uid).put("expected",ur.getString("revision")).put("title",JSONObject.NULL).put("body",uBody+"-v4").put("sources",keep));
            click("確認刪除");settled();require(nativeValue("v15_a_moment_get",new JSONObject().put("id",mid)).getString("revision").equals(corrected.getString("revision")),"Stale preview deleted source");snapshot("after-stale-delete");
            openMoment(mBody+"-corrected");click("刪除片刻…");click("取消，不刪除");require(nativeValue("v15_a_moment_get",new JSONObject().put("id",mid)).getString("revision").equals(corrected.getString("revision")),"Cancel changed source");
            openMoment(mBody+"-corrected");click("刪除片刻…");click("確認刪除");settled();
            JSONObject retained=nativeValue("v15_a_understanding_get",new JSONObject().put("id",uid));require(retained.getJSONArray("refs").getJSONObject(0).getString("state").equals("removed"),"Deleted source not removed");require(retained.getString("body").equals(uBody+"-v4"),"Deleted user's own words");snapshot("after-first-source-delete");
            openMoment(mark+"later");click("刪除片刻…");click("確認刪除");settled();openUnderstanding(uBody);click("修訂我的理解");fill("#a-body",uBody+"-all-removed-edit");saveUi();
            JSONObject all=nativeValue("v15_a_understanding_get",new JSONObject().put("id",uid));require(all.getJSONArray("refs").getJSONObject(0).getString("state").equals("removed")&&all.getJSONArray("refs").getJSONObject(1).getString("state").equals("removed"),"All-removed revision mismatch");
            click("刪除這份理解…");click("確認刪除");settled();recreate();
            require(!text().contains(uBody+"-all-removed-edit"),"Deleted understanding reappeared after recreation");require(nativeValue("v15_a_moment_get",new JSONObject().put("id",standaloneId)).getString("content").equals(mark+"standalone"),"Understanding deletion removed another moment");
            capture("05-after-deletion");passed("A-E4-A-E5","Correct/no rebind, stale re-preview, cancel, remove both sources, all-removed edit, delete understanding, Activity no resurrection");
            snapshot("after-ui");sync();event("same-process-end",new JSONObject().put("pid",android.os.Process.myPid()).put("uid",android.os.Process.myUid()));
            require(cases.length()==EXPECTED_CASES.length,"Missing/zero UI case groups");
            for(int i=0;i<EXPECTED_CASES.length;i++)require(EXPECTED_CASES[i].equals(cases.getJSONObject(i).getString("case")),"Unexpected UI case order/name");
            status="PASS";
        }catch(Throwable e){event("FAIL",android.util.Log.getStackTraceString(e));try{if(base!=null){capture("failure");sync();snapshot("failure-profile");}}catch(Throwable capture){event("capture_failure",capture.toString());}}
        finally {
            try{if(base!=null){write("LIFECYCLE.json",events.toString(2));write("UI_SUITE.json",new JSONObject().put("status",status).put("cases",cases).put("new_ids",new JSONArray(ids)).put("new_ops",new JSONArray(ops)).put("scope","Real original APK WebView plus explicitly injected delivery faults; no replacement native store").toString(2));finishResult.putString("base",base.getAbsolutePath());}}catch(Throwable e){finishResult.putString("evidence_error",e.toString());}
            try{if(application!=null&&lifecycle!=null)application.unregisterActivityLifecycleCallbacks(lifecycle);}catch(Throwable e){finishResult.putString("observer_cleanup_error",e.toString());}
            try{if(status.equals("PASS"))eval("(()=>{const b=window.__b1;if(b){window.__TAURI_INTERNALS__.invoke=b.original;delete window.__b1}return true})()");}catch(Throwable e){status="FAIL";finishResult.putString("hook_cleanup_error",e.toString());}
            finishResult.putInt("cases",cases.length());finishResult.putString("status",status);finish(status.equals("PASS")?Activity.RESULT_OK:Activity.RESULT_CANCELED,finishResult);
        }
    }
}
