package com.lifeos.review.v15.a.b1b2;

import android.app.Service;
import android.content.Intent;
import android.os.IBinder;
import java.io.File;
import java.nio.charset.StandardCharsets;
import org.json.JSONObject;

public class WorkerService extends Service {
    private boolean started;
    @Override public IBinder onBind(Intent intent){return null;}
    @Override public int onStartCommand(Intent intent,int flags,int startId){
        if (started || intent==null) { stopSelf(startId); return START_NOT_STICKY; }
        started=true;
        final String base=intent.getStringExtra("base"),request=intent.getStringExtra("request");
        new Thread(()->{
            try {
                NativeBridge.init(this,base);
                String result=NativeBridge.run(request);
                String token=new JSONObject(request).getString("token");
                NativeBridge.writeNew(new File(base,token+".returned.json"),result.getBytes(StandardCharsets.UTF_8));
            } catch(Throwable e){ android.util.Log.e("LifeOsProof","worker returned unexpectedly",e); }
            finally {stopSelf(startId);}
        },"owned-proof-worker").start();
        return START_NOT_STICKY;
    }
}
