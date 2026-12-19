package com.lifeos.review.v15.a.b1b2;
import android.app.Activity;
import android.os.Bundle;
import android.view.WindowManager;
import android.widget.TextView;
public final class ProofActivity extends Activity {
    @Override public void onCreate(Bundle state){
        super.onCreate(state);getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        TextView view=new TextView(this);view.setPadding(30,50,30,30);view.setText("Life OS — PLATFORM PROOF\nIsolated synthetic fixtures only.\nControlled by the signed instrumentation runner.\nNot the accepted Android A application.");setContentView(view);
    }
}
