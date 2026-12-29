package com.lifeos.review.v15.core.credentials;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.pm.ApplicationInfo;
import android.content.pm.PackageInfo;
import android.content.pm.PackageManager;
import android.os.Build;
import android.os.SystemClock;
import android.provider.Settings;
import android.util.Base64;
import android.view.WindowManager;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.Arrays;
import java.util.Date;
import java.util.function.Consumer;

import static com.lifeos.review.v15.core.credentials.TrialPolicy.require;

/** App-private, no-backup, independent Keystore alias. Never loads the Gemini key. */
final class NativeTrial {
    private final Activity host;
    private final TrialBackend backend;
    private boolean armed;
    private String activeId;
    private int reservation;

    NativeTrial(Activity activity) {
        host = activity;
        backend = new TrialBackend(activity);
    }

    @SuppressWarnings("deprecation")
    private long identity() throws Exception {
        require(TrialBuild.ENABLED && android.os.Process.is64Bit()
                && Arrays.asList(Build.SUPPORTED_ABIS).contains("arm64-v8a"));
        PackageInfo p = host.getPackageManager().getPackageInfo(host.getPackageName(), PackageManager.GET_SIGNATURES);
        TrialUpdate.requireUpdate(p.packageName, p.versionCode, p.versionName,
                p.firstInstallTime, p.lastUpdateTime, System.currentTimeMillis());
        require(p.signatures != null && p.signatures.length == 1
                && (host.getApplicationInfo().flags & (ApplicationInfo.FLAG_DEBUGGABLE | ApplicationInfo.FLAG_ALLOW_BACKUP)) == 0);
        byte[] digest = MessageDigest.getInstance("SHA-256").digest(p.signatures[0].toByteArray());
        StringBuilder hex = new StringBuilder();
        for (byte b : digest) hex.append(String.format(java.util.Locale.ROOT, "%02x", b & 255));
        require("e7e995b7c0b8e4c13238172e37d07b7ef4875e27c4f1da2c9a45c204c9a5858e".contentEquals(hex));
        require(Settings.Global.getInt(host.getContentResolver(), Settings.Global.AUTO_TIME) == 1);
        return p.firstInstallTime;
    }

    private TrialPolicy read() throws Exception {
        long installed = identity();
        byte[] blob = backend.read();
        require(blob != null);
        TrialPolicy state = TrialUpdate.restore(new String(backend.open(blob), StandardCharsets.US_ASCII));
        require(state.wall >= installed);
        verify(state, state.grant);
        state.checkClock(System.currentTimeMillis(), SystemClock.elapsedRealtime(),
                Settings.Global.getInt(host.getContentResolver(), Settings.Global.BOOT_COUNT));
        return state;
    }

    private void verify(TrialPolicy state, String grant) throws Exception {
        require(grant.matches("[A-Za-z0-9_-]{90,100}"));
        state.verify(Base64.decode(TrialPolicy.ISSUER, Base64.DEFAULT),
                Base64.decode(grant, Base64.URL_SAFE | Base64.NO_WRAP | Base64.NO_PADDING));
    }

    private void save(TrialPolicy state) throws Exception {
        byte[] sealed = backend.seal(state.record().getBytes(StandardCharsets.US_ASCII));
        backend.write(sealed);
        require(Arrays.equals(backend.read(), sealed));
    }

    synchronized void stop() {
        armed = false;
        activeId = null;
        reservation = 0;
    }

    synchronized String readiness() {
        if (System.currentTimeMillis() >= TrialPolicy.END) return "expired";
        try {
            TrialPolicy s = read();
            if (armed) require(s.installation.equals(activeId));
            return TrialUpdate.readiness(s, armed);
        } catch (Exception unavailable) {
            return "denied";
        }
    }

    synchronized void check(boolean sending) throws Exception {
        require(armed);
        try {
            TrialPolicy s = read();
            require(s.installation.equals(activeId) && !s.grant.isEmpty());
            if (sending) require(!s.pending && s.used < TrialPolicy.LIMIT);
        } catch (Exception ex) {
            if (!sending) stop();
            throw ex;
        }
    }

    synchronized void reserve() throws Exception {
        require(armed);
        try {
            TrialPolicy s = read();
            require(s.installation.equals(activeId));
            s.reserve();
            save(s);
            reservation = s.used;
        } catch (Exception ex) {
            stop();
            throw ex;
        }
    }

    synchronized void success() throws Exception {
        require(armed && reservation > 0);
        TrialPolicy s = read();
        TrialUpdate.settle(s, activeId, reservation);
        save(s);
        reservation = 0;
    }

    private synchronized void enable(String id, int used, boolean pending) throws Exception {
        TrialPolicy s = read();
        require(s.installation.equals(id) && reservation == 0);
        TrialUpdate.resume(s, used, pending);
        save(s);
        activeId = id;
        armed = true;
        reservation = 0;
    }

    synchronized void manage(Consumer<String> finish) {
        String end = new Date(TrialPolicy.END).toString();
        try {
            TrialPolicy s = read();
            // Opening status must not acknowledge a pending attempt. The
            // original version also persisted clock progress on inspection.
            save(s);
            if (s.pending) stop();
            String status = s.used >= TrialPolicy.LIMIT ? "額度已用完。" :
                    s.pending ? "上次結果待核對。先查看傳送紀錄和服務用量，請勿重送原請求。" :
                    armed ? "已開啟。" : "目前已停用。";
            AlertDialog.Builder b = new AlertDialog.Builder(host)
                    .setTitle("本人限定查核 · 原裝置更新")
                    .setMessage(status+"\n已用 "+s.used+" / 48 次 · 截止 "+end+
                        "\n\n限本人原查核裝置及合成內容。請先確認成年、所在地及開發測試條款適用，專案未開計費且有免費額度。每次送出仍須另行同意。")
                    .setNegativeButton("關閉", (d,i)->finish.accept("cancelled"))
                    .setOnCancelListener(d->finish.accept("cancelled"));
            if (armed) b.setNeutralButton("停用",(d,i)->{stop();finish.accept("disabled");});
            if ((!armed || s.pending) && s.used < TrialPolicy.LIMIT)
                b.setPositiveButton(s.pending ? "已核對，繼續查核" : "確認資格並開啟", (d,i)->{
                    try {
                        require(!host.isFinishing() && !host.isDestroyed() && host.getWindow().getDecorView().isShown());
                        enable(s.installation, s.used, s.pending);
                        finish.accept("enabled");
                    } catch (Exception ex) { stop(); finish.accept("denied"); }
                });
            AlertDialog dialog = b.create();
            dialog.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);
            dialog.show();
        } catch (Exception ex) {
            stop();
            finish.accept("denied");
        }
    }
}
