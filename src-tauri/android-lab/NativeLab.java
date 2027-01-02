package com.lifeos.review.v15.lab.credentials;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.pm.ApplicationInfo;
import android.content.pm.PackageInfo;
import android.content.pm.PackageManager;
import android.os.Build;
import android.view.WindowManager;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.Arrays;
import java.util.function.Consumer;

import static com.lifeos.review.v15.lab.credentials.LabPolicy.require;

/**
 * App-private, no-backup, independent Keystore alias for Life OS Lab.
 * Pins the Founder's long-term non-production signing certificate SHA-256,
 * enforces non-debuggable / no-backup / ARM64, and never loads the Gemini key.
 */
final class NativeLab {
    private final Activity host;
    private final LabBackend backend;
    private boolean armed;
    private String activeId;
    private int reservation;

    NativeLab(Activity activity) {
        host = activity;
        backend = new LabBackend(activity);
    }

    @SuppressWarnings("deprecation")
    private void identity() throws Exception {
        require(LabBuild.ENABLED && LabPolicy.validSha256(LabBuild.SIGNER_SHA256)
                && android.os.Process.is64Bit()
                && Arrays.asList(Build.SUPPORTED_ABIS).contains("arm64-v8a"));
        PackageInfo p = host.getPackageManager().getPackageInfo(
                host.getPackageName(), PackageManager.GET_SIGNATURES);
        require("com.lifeos.review.v15.lab".equals(p.packageName));
        require(p.signatures != null && p.signatures.length == 1
                && (host.getApplicationInfo().flags
                & (ApplicationInfo.FLAG_DEBUGGABLE | ApplicationInfo.FLAG_ALLOW_BACKUP)) == 0);
        byte[] digest = MessageDigest.getInstance("SHA-256").digest(p.signatures[0].toByteArray());
        StringBuilder hex = new StringBuilder();
        for (byte b : digest) hex.append(String.format(java.util.Locale.ROOT, "%02x", b & 255));
        require(LabBuild.SIGNER_SHA256.contentEquals(hex));
    }

    private LabPolicy readOrInit(boolean createIfMissing) throws Exception {
        identity();
        byte[] blob = backend.read();
        if (blob == null) {
            require(createIfMissing);
            LabPolicy fresh = new LabPolicy();
            save(fresh);
            return fresh;
        }
        String raw = new String(backend.open(blob), StandardCharsets.US_ASCII);
        LabPolicy state = new LabPolicy(raw);
        require(raw.equals(state.record()));
        return state;
    }

    private void save(LabPolicy state) throws Exception {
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
        try {
            identity();
            byte[] blob = backend.read();
            if (blob == null) return "disabled";
            String raw = new String(backend.open(blob), StandardCharsets.US_ASCII);
            LabPolicy s = new LabPolicy(raw);
            require(raw.equals(s.record()));
            if (armed) require(s.installation.equals(activeId));
            return LabPolicy.readiness(s, armed);
        } catch (Exception unavailable) {
            return "denied";
        }
    }

    synchronized void check(boolean sending) throws Exception {
        require(armed);
        try {
            LabPolicy s = readOrInit(false);
            require(s.installation.equals(activeId));
            if (sending) require(!s.pending);
        } catch (Exception ex) {
            if (!sending) stop();
            throw ex;
        }
    }

    synchronized void reserve() throws Exception {
        require(armed);
        try {
            LabPolicy s = readOrInit(false);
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
        LabPolicy s = readOrInit(false);
        LabPolicy.settle(s, activeId, reservation);
        save(s);
        reservation = 0;
    }

    private synchronized void enable(String id, int used, boolean pending) throws Exception {
        LabPolicy s = readOrInit(true);
        require(s.installation.equals(id) && reservation == 0);
        LabPolicy.resume(s, used, pending);
        save(s);
        activeId = id;
        armed = true;
        reservation = 0;
    }

    synchronized void manage(Consumer<String> finish) {
        try {
            LabPolicy s = readOrInit(true);
            if (s.pending) stop();
            String status = s.pending
                    ? "上次送出結果待核對。請先查看「審閱與傳送紀錄」和 Google AI Studio 用量，不要重送原請求。"
                    : armed ? "已開啟。" : "目前已停用。";
            AlertDialog.Builder b = new AlertDialog.Builder(host)
                    .setTitle("Life OS Lab · 獨立合成測試")
                    .setMessage(status
                            + "\n本機累計已登記送出：" + s.used + " 次"
                            + "\n\n此版本與舊版 Life OS Core 完全隔離，無 7 天或 48 次強制截止鎖，但仍維持合成測試限定、每輪明示同意與不自動重送。請自行確認 Gemini API Key 專案未開計費且在免費額度內。")
                    .setNegativeButton("關閉", (d, i) -> finish.accept("cancelled"))
                    .setOnCancelListener(d -> finish.accept("cancelled"));
            if (armed) {
                b.setNeutralButton("停用", (d, i) -> {
                    stop();
                    finish.accept("disabled");
                });
            }
            if (!armed || s.pending) {
                b.setPositiveButton(s.pending ? "已核對，繼續測試" : "確認並開啟測試", (d, i) -> {
                    try {
                        require(!host.isFinishing() && !host.isDestroyed()
                                && host.getWindow().getDecorView().isShown());
                        enable(s.installation, s.used, s.pending);
                        finish.accept("enabled");
                    } catch (Exception ex) {
                        stop();
                        finish.accept("denied");
                    }
                });
            }
            AlertDialog dialog = b.create();
            dialog.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);
            dialog.show();
        } catch (Exception ex) {
            stop();
            finish.accept("denied");
        }
    }
}
