package com.lifeos.review.v15.core.credentials;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.ClipData;
import android.content.ClipDescription;
import android.content.ClipboardManager;
import android.content.Context;
import android.content.Intent;
import android.net.Uri;
import android.os.Build;
import android.os.PersistableBundle;
import android.text.InputType;
import android.view.View;
import android.view.WindowManager;
import android.view.inputmethod.EditorInfo;
import android.widget.EditText;
import androidx.activity.result.ActivityResult;
import androidx.lifecycle.Lifecycle;
import androidx.lifecycle.LifecycleOwner;
import app.tauri.annotation.ActivityCallback;
import app.tauri.annotation.Command;
import app.tauri.annotation.TauriPlugin;
import app.tauri.plugin.Invoke;
import app.tauri.plugin.JSObject;
import app.tauri.plugin.Plugin;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
import java.util.concurrent.atomic.AtomicBoolean;

/** Only called by the native bridge. No WebView plugin permission, secret getter or path API. */
@TauriPlugin
public final class CorePlugin extends Plugin {
    private final Activity host;
    private final NativeTrial trial;
    private final CredentialStore store;
    private final AtomicBoolean busy = new AtomicBoolean();
    private byte[] pending;
    private volatile boolean foreground;
    private volatile String epoch = java.util.UUID.randomUUID().toString();

    @Override public void onPause() {
        foreground = false;
        epoch = java.util.UUID.randomUUID().toString();
    }
    @Override public void onResume() { foreground = true; }

    // No WebView invocation permission. Returned only to the Rust HTTPS client.
    @Command public void nativeLease(Invoke call) {
        try {
            if (busy.get() || !foreground || host.isFinishing() || host.isDestroyed()) throw new SecurityException();
            JSObject data = new JSObject();
            String stamp = epoch;
            String op = call.getArgs().getString("operation");
            if ("reserve".equals(op) || "success".equals(op)) {
                if (!stamp.equals(call.getArgs().getString("expected"))) throw new SecurityException();
                if ("reserve".equals(op)) trial.reserve();
                else trial.success();
            } else if ("preview".equals(op) || "key".equals(op)) {
                trial.check(true);
            } else if ("epoch".equals(op)) {
                // Local history/cleanup uses a lease too, including when generation is off.
                try { trial.check(false); }
                catch (Exception denied) { data.put("epoch", "inactive-" + stamp); }
            } else throw new SecurityException();
            if (!data.has("epoch")) data.put("epoch", stamp);
            if ("key".equals(op)) {
                String key = store.load();
                if (key != null) data.put("key", key);
            }
            if (!stamp.equals(epoch) || !foreground || busy.get()) throw new SecurityException();
            call.resolve(data);
        } catch (Exception ignored) { call.reject("core_inactive"); }
    }

    public CorePlugin(Activity activity) {
        super(activity);
        if (!"com.lifeos.review.v15.core".equals(activity.getPackageName())) throw new SecurityException();
        host = activity;
        trial = new NativeTrial(activity);
        // The Tauri plugin can register after the Activity's first onResume.
        // Read the actual lifecycle on the UI thread, never assume foreground.
        final String initial = epoch;
        activity.runOnUiThread(() -> {
            if (activity instanceof LifecycleOwner && initial.equals(epoch)
                    && !activity.isFinishing() && !activity.isDestroyed()) {
                foreground = ((LifecycleOwner)activity).getLifecycle().getCurrentState()
                        .isAtLeast(Lifecycle.State.RESUMED);
            }
        });
        store = new CredentialStore(new AndroidCredentialBackend(activity));
    }

    private boolean acquire(Invoke call) {
        if (busy.compareAndSet(false, true)) return true;
        call.reject("core_busy");
        return false;
    }

    private void end(Invoke call, String state) {
        pending = null;
        busy.set(false);
        if (state == null) { call.reject("core_unavailable"); return; }
        JSObject result = new JSObject();
        result.put("state", state);
        call.resolve(result);
    }

    @Command public void credential(Invoke call) {
        if (!acquire(call)) return;
        host.runOnUiThread(() -> {
            try {
                String action = call.getArgs().getString("action");
                if ("readiness".equals(action)) {
                    end(call, foreground && !host.isFinishing() && !host.isDestroyed()
                            ? trial.readiness() : "denied");
                    return;
                }
                if ("status".equals(action)) {
                    end(call, store.load() == null ? "empty" : "stored");
                    return;
                }
                epoch = java.util.UUID.randomUUID().toString();
                if ("trial".equals(action)) {
                    if (!foreground || host.isFinishing() || host.isDestroyed()) throw new SecurityException();
                    trial.manage(state -> end(call, state));
                    return;
                }
                boolean clear = "clear".equals(action);
                if (!clear) {
                    try { trial.check(true); }
                    catch (Exception denied) { end(call, "denied"); return; }
                }
                if (!clear && !"enter".equals(action)) throw new SecurityException();
                EditText input = new EditText(host);
                input.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_PASSWORD);
                input.setSingleLine(true);
                input.setSaveEnabled(false);
                if (Build.VERSION.SDK_INT >= 26) {
                    input.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS);
                    input.setImeOptions(EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING);
                }
                AlertDialog.Builder builder = new AlertDialog.Builder(host)
                    .setTitle(clear ? "清除這個 App 的 Gemini 金鑰？" : "輸入或更新 Gemini 金鑰")
                    .setMessage(clear ? "不會撤銷服務端的金鑰。" : "只在本機加密保管，會取代原金鑰。這一步不會連線。")
                    .setOnCancelListener(d -> { input.getText().clear(); end(call,"cancelled"); })
                    .setNegativeButton("取消", (d,i) -> { input.getText().clear(); end(call,"cancelled"); })
                    .setPositiveButton(clear ? "確認清除" : "儲存在本機", (d,i) -> {
                        try {
                            if (clear) trial.stop();
                            else trial.check(true);
                            store.replace(clear ? null : input.getText().toString());
                            end(call, clear ? "empty" : "stored");
                        } catch (Exception ignored) { end(call,null); }
                        finally { input.getText().clear(); }
                    });
                if (!clear) builder.setView(input);
                AlertDialog dialog = builder.create();
                dialog.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);
                dialog.show();
            } catch (Exception ignored) { end(call,null); }
        });
    }

    @Command public void document(Invoke call) {
        if (!acquire(call)) return;
        host.runOnUiThread(() -> {
            try {
                pending = call.getArgs().getString("document").getBytes(StandardCharsets.UTF_8);
                Intent intent = new Intent(Intent.ACTION_CREATE_DOCUMENT)
                    .addCategory(Intent.CATEGORY_OPENABLE).setType("application/json")
                    .putExtra(Intent.EXTRA_LOCAL_ONLY, true)
                    .putExtra(Intent.EXTRA_TITLE, "Life-OS-Core.json");
                startActivityForResult(call, intent, "created");
            } catch (Exception ignored) { end(call,null); }
        });
    }

    @ActivityCallback public void created(Invoke call, ActivityResult result) {
        if (result.getResultCode() != Activity.RESULT_OK) { end(call, "cancelled"); return; }
        byte[] bytes = pending;
        new Thread(() -> {
            try {
                Uri uri = result.getData().getData();
                if (bytes == null || !"content".equals(uri.getScheme())) throw new SecurityException();
                try (OutputStream out = host.getContentResolver().openOutputStream(uri, "wt")) {
                    out.write(bytes);
                    out.flush();
                }
                end(call,"written");
            } catch (Exception ignored) { end(call,null); }
        }).start();
    }

    @Command public void copySensitive(Invoke call) {
        if (!acquire(call)) return;
        host.runOnUiThread(() -> {
            try {
                if (!foreground || host.isFinishing() || host.isDestroyed()) throw new SecurityException();
                String text = call.getArgs().getString("text");
                if (text == null || text.trim().isEmpty()) throw new IllegalArgumentException();
                ClipboardManager manager = (ClipboardManager) host.getSystemService(Context.CLIPBOARD_SERVICE);
                if (manager == null) throw new IllegalStateException();
                ClipData clip = ClipData.newPlainText("Life OS 討論文字", text);
                PersistableBundle extras = new PersistableBundle();
                if (Build.VERSION.SDK_INT >= 33) {
                    extras.putBoolean(ClipDescription.EXTRA_IS_SENSITIVE, true);
                } else {
                    extras.putBoolean("android.content.extra.IS_SENSITIVE", true);
                }
                clip.getDescription().setExtras(extras);
                manager.setPrimaryClip(clip);
                end(call, "copied");
            } catch (Exception ignored) { end(call, null); }
        });
    }
}
