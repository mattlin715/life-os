package com.lifeos.review.v15.a.b1b2.runner;
import android.app.*;
import android.content.*;
import android.os.*;
import android.system.Os;
import com.lifeos.review.v15.a.b1b2.NativeBridge;
import java.io.*;
import java.nio.charset.StandardCharsets;
import org.json.*;

public final class PlatformProbe extends Instrumentation {
    private String run,scope;
    @Override public void onCreate(Bundle args){super.onCreate(args);run=args==null?null:args.getString("run");scope=args==null?"all":args.getString("scope","all");start();}
    @Override public void onStart(){
        Bundle result=new Bundle();
        try {
            if(run==null || !run.matches("[A-Za-z0-9_-]{8,80}"))throw new IllegalArgumentException("bounded fresh run ID required");
            String[] expected;
            if("remaining".equals(scope))expected=new String[]{"R07_RACE","B1_OWNER","B1_RECEIPT","B1_PENDING"};
            else if("all".equals(scope))expected=new String[]{"R01","R02","R03","R04","R05_OS","R05_SQLITE","R06_FK","R06_PROJECTION","R06_RECEIPT","R06_GRAPH","R07_MIXED","R07_RACE","B1_OWNER","B1_RECEIPT","B1_PENDING"};
            else throw new IllegalArgumentException("unknown fixed proof scope");
            Context c=getTargetContext();if(!"com.lifeos.review.v15.a.b1b2".equals(c.getPackageName()))throw new SecurityException("wrong target");
            File parent=new File(c.getFilesDir(),"proofs");if(!parent.exists()&&!parent.mkdir())throw new IOException("proof parent");Os.chmod(parent.getPath(),0700);
            File base=new File(parent,run);if(!base.mkdir())throw new IOException("run already exists; no retry");Os.chmod(base.getPath(),0700);
            Intent intent=new Intent();intent.setClassName(c.getPackageName(),c.getPackageName()+".ProofActivity");intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
            Activity activity=startActivitySync(intent);waitForIdleSync();
            NativeBridge.init(c,base.getAbsolutePath());
            String raw=NativeBridge.run(new JSONObject().put("role","suite").put("scope",scope).toString());
            NativeBridge.writeNew(new File(base,"NATIVE_SUITE.json"),raw.getBytes(StandardCharsets.UTF_8));
            JSONArray deaths=new JSONArray();
            if(Build.VERSION.SDK_INT>=30){
                ActivityManager am=(ActivityManager)c.getSystemService(Context.ACTIVITY_SERVICE);
                for(ApplicationExitInfo e:am.getHistoricalProcessExitReasons(c.getPackageName(),0,64)){
                    JSONObject row=new JSONObject();row.put("pid",e.getPid());row.put("process",e.getProcessName());row.put("reason",e.getReason());row.put("status",e.getStatus());row.put("timestamp",e.getTimestamp());row.put("description",e.getDescription());deaths.put(row);
                }
            }
            NativeBridge.writeNew(new File(base,"APPLICATION_EXIT_INFO.json"),deaths.toString(2).getBytes(StandardCharsets.UTF_8));
            JSONArray cases=new JSONObject(raw).getJSONArray("results");int passed=0,other=0;
            if(cases.length()!=expected.length)throw new AssertionError("Missing/zero proof cases: "+cases.length()+" expected "+expected.length);
            for(int i=0;i<expected.length;i++)if(!expected[i].equals(cases.getJSONObject(i).getString("case")))throw new AssertionError("Unexpected proof case order/name");
            for(int i=0;i<cases.length();i++){String s=cases.getJSONObject(i).getJSONObject("result").optString("status");if(s.equals("PASS")||s.equals("REFUSAL_PASS"))passed++;else other++;}
            result.putString("base",base.getAbsolutePath());result.putInt("cases",cases.length());result.putInt("passed",passed);result.putInt("not_passed",other);result.putString("scope","native test fixtures; not original AppHandle provenance");finish(other==0?Activity.RESULT_OK:Activity.RESULT_CANCELED,result);
        }catch(Throwable e){result.putString("error",android.util.Log.getStackTraceString(e));finish(Activity.RESULT_CANCELED,result);}
    }
}
