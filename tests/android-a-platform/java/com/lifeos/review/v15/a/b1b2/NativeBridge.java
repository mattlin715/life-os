package com.lifeos.review.v15.a.b1b2;

import android.content.Context;
import android.content.Intent;
import android.system.Os;
import java.io.File;
import java.io.FileOutputStream;
import java.nio.charset.StandardCharsets;
import org.json.JSONObject;

/** Private test APK bridge. Never registered as a Tauri command or exported component. */
public final class NativeBridge {
    private static Context context;
    private static String base;
    static { System.loadLibrary("proof_jni"); }
    private static native String nativeRun(String base, String request);
    public static synchronized void init(Context c, String b) throws Exception {
        if (!"com.lifeos.review.v15.a.b1b2".equals(c.getPackageName())) throw new SecurityException("wrong test package");
        String selected=selectFixtureBase(c,b);
        context=c.getApplicationContext(); base=selected;
        writeNew(new File(base,"root-selection-"+android.os.Process.myPid()+".json"),
            new JSONObject().put("native_context",c.getApplicationInfo().dataDir).put("requested",b).put("selected",base)
                .put("pid",android.os.Process.myPid()).put("uid",android.os.Process.myUid())
                .put("scope","test-package fixture capability only; original product alias resolver unchanged")
                .toString(2).getBytes(StandardCharsets.UTF_8));
    }
    private static boolean directory(android.system.StructStat m){return (m.st_mode&0170000)==0040000;}
    private static String identity(android.system.StructStat m){return m.st_dev+","+m.st_ino+","+m.st_uid+","+m.st_gid+","+m.st_mode;}
    private static String systemFacts()throws Exception{
        StringBuilder facts=new StringBuilder();
        for(String path:new String[]{"/data","/data/user","/data/data"}){
            android.system.StructStat m=Os.lstat(path);
            if(!directory(m)||(m.st_uid!=0&&m.st_uid!=1000)||(m.st_mode&0002)!=0||((m.st_mode&0020)!=0&&m.st_gid!=0&&m.st_gid!=1000))throw new SecurityException("unknown OS namespace");
            facts.append(identity(m)).append(";");
        }
        android.system.StructStat link=Os.lstat("/data/user/0");
        if((link.st_mode&0170000)!=0120000||(link.st_uid!=0&&link.st_uid!=1000)||!Os.readlink("/data/user/0").equals("/data/data"))throw new SecurityException("unknown OS alias");
        return facts.append(identity(link)).toString();
    }
    private static String selectFixtureBase(Context c,String requested)throws Exception{
        final String pkg="com.lifeos.review.v15.a.b1b2",logical="/data/user/0/"+pkg,physical="/data/data/"+pkg;
        String nativeDir=c.getApplicationInfo().dataDir;
        if(!nativeDir.equals(logical)&&!nativeDir.equals(physical))throw new SecurityException("unknown test-app namespace");
        String prefix=nativeDir+"/files/proofs/";
        String candidatePrefix=requested.startsWith(prefix)?prefix:(requested.startsWith(physical+"/files/proofs/")?physical+"/files/proofs/":null);
        if(candidatePrefix==null)throw new SecurityException("root outside test app");
        String run=requested.substring(candidatePrefix.length());if(!run.matches("[A-Za-z0-9_-]{8,80}"))throw new SecurityException("run shape");
        String selectedDir=nativeDir,system=null;
        if(nativeDir.equals(logical)&&(Os.lstat("/data/user/0").st_mode&0170000)==0120000){system=systemFacts();selectedDir=physical;}
        android.system.StructStat original=Os.lstat(nativeDir),selected=Os.lstat(selectedDir);
        if(!directory(original)||!identity(original).equals(identity(selected))||original.st_uid!=android.os.Process.myUid()||(original.st_mode&0077)!=0)throw new SecurityException("test-app directory identity");
        String selectedBase=selectedDir+"/files/proofs/"+run;
        for(String path:new String[]{selectedDir,selectedDir+"/files",selectedDir+"/files/proofs",selectedBase}){
            android.system.StructStat m=Os.lstat(path);
            if(!directory(m)||m.st_uid!=android.os.Process.myUid()||(m.st_mode&0002)!=0)throw new SecurityException("private test subtree symlink/owner");
        }
        // Recheck both spellings and the OS-owned alias; never generic canonicalize.
        if(!identity(original).equals(identity(Os.lstat(nativeDir)))||!identity(selected).equals(identity(Os.lstat(selectedDir)))||(system!=null&&!system.equals(systemFacts())))throw new SecurityException("test-root identity drift");
        return selectedBase;
    }
    public static String run(String request) { return nativeRun(base, request); }
    // Called only by the native fixed-case launcher in this test app process.
    public static int spawn(String request) {
        try {
            JSONObject value=new JSONObject(request);
            String root=value.getString("root");
            if (!root.startsWith(base+"/") || root.contains("..")) throw new SecurityException("worker root");
            if (!value.getString("token").matches("[A-Za-z0-9_-]{1,80}")) throw new SecurityException("worker token");
            // One fixed native-crash slot per checkpoint. Avoid reusing a repeatedly
            // crashing Android process; no general process-name/entry input.
            String[] tokens={"r01-tx","r01-ack","r02-hot","r03","r05_os","r05_sqlite","r06_fk","r06_projection","r06_receipt","r06_graph","r07-race","b1-pending"};
            int slot=-1;for(int i=0;i<tokens.length;i++)if(tokens[i].equals(value.getString("token")))slot=i+1;
            if(slot<0)throw new SecurityException("unknown fixed checkpoint");
            Intent intent=new Intent();intent.setClassName(context.getPackageName(),context.getPackageName()+".WorkerService"+(slot==1?"":String.valueOf(slot)));
            intent.putExtra("base",base); intent.putExtra("request",request);
            if (context.startService(intent)==null) return 2;
            return 0;
        } catch (Throwable e) { android.util.Log.e("LifeOsProof","worker launch failed",e); return 1; }
    }
    public static void writeNew(File path, byte[] bytes) throws Exception {
        if (!path.createNewFile()) throw new IllegalStateException("refuse overwrite: "+path.getName());
        Os.chmod(path.getAbsolutePath(),0600);
        try(FileOutputStream f=new FileOutputStream(path)){ f.write(bytes); f.flush(); f.getFD().sync(); }
    }
}
