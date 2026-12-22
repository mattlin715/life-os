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
    Status,
    Enter,
    Clear,
}

pub(crate) fn init() -> TauriPlugin<Wry> {
    Builder::new("core-local")
        .setup(|app, api| {
            let handle = api
                .register_android_plugin("com.lifeos.review.v15.core.credentials", "CorePlugin")?;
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
    Stored,
    Empty,
    Written,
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

// Never returned from a renderer invoke. Native-only plugin has no ACL grant.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct NativeLease {
    epoch: String,
    key: Option<String>,
}
fn lease(app: &tauri::AppHandle, include: bool) -> Result<NativeLease, &'static str> {
    app.state::<Bridge>()
        .0
        .run_mobile_plugin::<NativeLease>("nativeLease", json!({"include":include}))
        .map_err(|_| "core_inactive")
}
pub(crate) fn epoch(app: &tauri::AppHandle) -> Result<String, &'static str> {
    Ok(lease(app, false)?.epoch)
}
pub(crate) fn authorization(
    app: &tauri::AppHandle,
) -> Result<(String, reqwest::header::HeaderValue), &'static str> {
    let l = lease(app, true)?;
    let mut key = reqwest::header::HeaderValue::from_str(&l.key.ok_or("core_no_credential")?)
        .map_err(|_| "core_invalid_credential")?;
    key.set_sensitive(true);
    Ok((l.epoch, key))
}
