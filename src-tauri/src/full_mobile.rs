//! Native app settings and single-document Android system picker.
use serde_json::{json, Value};
use tauri::{
    plugin::{Builder, PluginHandle, TauriPlugin},
    Manager, Wry,
};
struct Bridge(PluginHandle<Wry>);

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Action {
    Readiness,
    Trial,
    Status,
    Enter,
    Clear,
}

pub(crate) fn init() -> TauriPlugin<Wry> {
    #[cfg(feature = "android-v15-lab")]
    const PLUGIN_PKG: &str = "com.lifeos.review.v15.lab.credentials";
    #[cfg(not(feature = "android-v15-lab"))]
    const PLUGIN_PKG: &str = "com.lifeos.review.v15.core.credentials";
    Builder::new("core-local")
        .setup(|app, api| {
            let handle = api.register_android_plugin(PLUGIN_PKG, "CorePlugin")?;
            app.manage(Bridge(handle));
            Ok(())
        })
        .build()
}

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
struct Reply {
    state: State,
}
#[derive(serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
enum State {
    Pending,
    Exhausted,
    Expired,
    Enabled,
    Disabled,
    Denied,
    Stored,
    Empty,
    Written,
    Copied,
    Cancelled,
}

fn call(app: &tauri::AppHandle, method: &str, args: Value) -> Result<Value, String> {
    app.state::<Bridge>()
        .0
        .run_mobile_plugin::<Reply>(method, args)
        .map(|v| json!(v))
        .map_err(|_| "core_mobile_unavailable".into())
}
pub(crate) fn credential(app: &tauri::AppHandle, action: Action) -> Result<Value, String> {
    call(app, "credential", json!({"action":action}))
}
pub(crate) fn document(app: &tauri::AppHandle, doc: Value) -> Result<Value, String> {
    call(app, "document", json!({"document":doc.to_string()}))
}
pub(crate) fn copy_sensitive(app: &tauri::AppHandle, text: &str) -> Result<Value, String> {
    call(app, "copySensitive", json!({"text":text}))
}

// Never returned from a renderer invoke. Native-only plugin has no ACL grant.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct NativeLease {
    epoch: String,
    key: Option<String>,
}
fn lease(
    app: &tauri::AppHandle,
    operation: &str,
    expected: Option<&str>,
) -> Result<NativeLease, &'static str> {
    app.state::<Bridge>()
        .0
        .run_mobile_plugin::<NativeLease>(
            "nativeLease",
            json!({"operation":operation,"expected":expected}),
        )
        .map_err(|_| "core_inactive")
}
pub(crate) fn epoch(app: &tauri::AppHandle) -> Result<String, &'static str> {
    Ok(lease(app, "epoch", None)?.epoch)
}
pub(crate) fn preview_epoch(app: &tauri::AppHandle) -> Result<String, &'static str> {
    Ok(lease(app, "preview", None)
        .map_err(|_| "core_trial_closed")?
        .epoch)
}
pub(crate) fn reserve(app: &tauri::AppHandle, expected: &str) -> Result<(), &'static str> {
    let l = lease(app, "reserve", Some(expected)).map_err(|_| "core_trial_closed")?;
    if l.epoch != expected {
        return Err("core_trial_closed");
    }
    Ok(())
}
pub(crate) fn success(app: &tauri::AppHandle, expected: &str) -> Result<(), &'static str> {
    lease(app, "success", Some(expected)).map(|_| ())
}
pub(crate) fn authorization(
    app: &tauri::AppHandle,
) -> Result<(String, reqwest::header::HeaderValue), &'static str> {
    let l = lease(app, "key", None).map_err(|_| "core_trial_closed")?;
    let mut key = reqwest::header::HeaderValue::from_str(&l.key.ok_or("core_no_credential")?)
        .map_err(|_| "core_invalid_credential")?;
    key.set_sensitive(true);
    Ok((l.epoch, key))
}
