"""Compile the actual counter and sync methods with an inert renderer and file sink."""
from pathlib import Path
import subprocess,sys,tempfile
root=Path(__file__).resolve().parent
probe=next(root.rglob("ProductionProbe.java"))
before=subprocess.check_output(["git","show","f9443b64f993ac13033b3e263dae5292bb24eb34:"+str(probe.relative_to(root.parents[1]))],cwd=root,text=True)
now=probe.read_text()
def section(source,start,end):
    return source[source.index("    private "+start):source.index("    private "+end)]
code=r"""
import java.util.*;
class Delta {
    static class JSONObject extends HashMap<String,Object>{
        public JSONObject put(String k,Object v){super.put(k,v);return this;}
        JSONObject getJSONObject(String k){return (JSONObject)get(k);}
        String getString(String k){return (String)get(k);}
        String toString(int depth){return toString();}
        boolean isNull(String k){return get(k)==null;}
    }
    static class JSONArray extends ArrayList<Object>{
        JSONArray(){super();}
        JSONArray(Collection<?> c){super(c);}
        JSONObject getJSONObject(int i){return (JSONObject)get(i);}
        int length(){return size();}
    }
    final Set<String> ids=new LinkedHashSet<>(),ops=new LinkedHashSet<>();
    final Map<String,JSONObject> effects=new LinkedHashMap<>();
    final JSONArray renderer=new JSONArray();
    String mode;
    void append(String op,String kind,String id){
        JSONObject req=new JSONObject().put("kind",kind).put("id",id);
        JSONObject res=new JSONObject().put("op_id",op);
        renderer.add(new JSONObject().put("request",req).put("result",res));
    }
    Delta(String m)throws Exception{
        mode=m;
        // Last renderer: earlier effects already recorded in the Java ledger.
        for(int i=1;i<=11;i++)append("op"+i,"setup","old");
        sync(); renderer.clear();
        append("op12","moment_delete","source");
    }
    void require(boolean ok,String why){if(!ok)throw new AssertionError(why);}
    void click(String label){
        if(!label.equals("保存"))throw new AssertionError(label);
        if(!mode.equals("zero"))append(mode.equals("repeat")?"op12":"op13",
            mode.equals("wrong-kind")?"moment_delete":"u_revise",mode.equals("wrong-id")?"other":"mine");
        if(mode.equals("double"))append("op14","u_revise","mine");
    }
    void until(String expr,String why){String count="window.__b1.effects.length==="+renderer.size();
        String detail="!!document.querySelector('main .a-prose')";
        require(expr.equals(count)||expr.equals(detail)||expr.equals(count+" && "+detail),why);}
    Object eval(String e){require(e.equals("window.__b1.effects"),e);return renderer;}
    void settled(){} String text(){return "";}
    void event(String name,Object value){} void write(String name,String value){}
    SYNC
    BEFORE
    NOW
    public static void main(String[] a)throws Exception{
        for(String mode:List.of("old","one","zero","double","repeat","wrong-kind","wrong-id")){
            Delta d=new Delta(mode);
            String refused=null;
            try{
                if(mode.equals("old"))d.oldSave();
                else d.saveUi("u_revise","mine");
            }catch(AssertionError e){refused=e.getMessage();}
            if(mode.equals("one"))d.require(refused==null && d.effects.size()==13,"single save regression");
            else d.require(refused!=null && (!mode.equals("old") || refused.equals("Expected one new native effect")),"false pass");
            System.out.println(mode+" "+(refused==null?"PASS delta=1":refused)+" ledger="+d.effects.size());
        }
    }
}
"""
sync=section(now,"void sync","JSONObject rpc")
assert sync==section(before,"void sync","JSONObject rpc")
code=code.replace("SYNC",sync).replace("BEFORE",section(before,"void saveUi","void capture").replace("void saveUi","void oldSave")).replace("NOW",section(now,"void singleEffect","JSONObject add"))
with tempfile.TemporaryDirectory(dir=sys.argv[2]) as out:
    path=Path(out)/"Delta.java"
    path.write_text(code)
    subprocess.run([sys.argv[1],path],check=True)
