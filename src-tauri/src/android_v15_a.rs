//! Fixed Android A IPC. SQLx futures stay on a blocking worker, not the UI
//! thread. Dropping an IPC waiter does not cancel/replay the owned native job.
use super::api::{Api, Input};
use super::*;
use tauri::{Manager, State, WebviewWindow};

#[derive(Default)]
pub(crate) struct AndroidState {
    // Admission failures are latched for this process, never engine-open polling.
    init: tokio::sync::Mutex<Option<Result<Arc<Api>, String>>>,
}
fn public_error(e: MigrationError) -> String {
    if e.code.len() <= 128 && e.code.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b':') { e.code }
    else { "blocked_preserved".into() }
}
async fn host(app: &tauri::AppHandle, state: &AndroidState) -> Result<Arc<Api>, String> {
    let mut init=state.init.lock().await;
    if init.is_none() { *init=Some(android_owner(app).await.map(|o|Arc::new(Api::new(o))).map_err(|e|e.code)); }
    init.as_ref().unwrap().clone()
}
enum Call {
    #[cfg(feature="android-v15-full")]
    Core(super::full_ipc::Command),
    Storage,
    Moments(usize,Option<String>), Moment(String,Option<String>),
    Understandings(usize,Option<String>), Understanding(String,Option<String>), ByMoment(String),
    Begin(Input), Abandon(String), Submit(String,Input),
    Status(String), Operations, Resolve(String), Acknowledge(String,bool),
}
pub(super) use super::owned_job;
async fn dispatch(window: WebviewWindow, state: Arc<AndroidState>, call: Call) -> Result<Value,String> {
    if window.label() != "main" || window.app_handle().config().identifier != APP {
        return Err("a_application_identity_preserved".into());
    }
    let app=window.app_handle().clone();
    // SQLx's existing generic verification futures do not promise Send. Running
    // them locally on this owned worker preserves all verifiers/connections;
    // no unsafe Send, new executor, UI-thread block_on or mutex-only lock.
    owned_job(move || tauri::async_runtime::block_on(async move {
        let api=host(&app,&state).await?;
        let result=match call {
            #[cfg(feature="android-v15-full")]
            Call::Core(super::full_ipc::Command::Credential{action})=>{
                if !matches!(&action, crate::full_mobile::Action::Readiness) {
                    api.comparison.clear().await;
                    api.reflection.cancel(None).await;
                }
                return crate::full_mobile::credential(&app,action)
            }
            #[cfg(feature="android-v15-full")]
            Call::Core(super::full_ipc::Command::Comparison{request})=>{
                // Revocation must still work after the foreground lease ends.
                let epoch=if matches!(&request,compare::Command::Cancel{..}) {
                    String::new()
                } else if matches!(&request,compare::Command::Dialogue{..}|compare::Command::Clarify{..}|compare::Command::Draft{..}) {
                    crate::full_mobile::preview_epoch(&app)?
                } else { crate::full_mobile::epoch(&app)? };
                api.comparison.run(&api.owner,request,&epoch).await
            }
            #[cfg(feature="android-v15-full")]
            Call::Core(super::full_ipc::Command::ComparisonSend{token,confirmed:true})=>api.comparison.send(&api.owner,&app,&token).await,
            #[cfg(feature="android-v15-full")]
            Call::Core(super::full_ipc::Command::CopySensitive{text,confirmed:true})=>{
                return crate::full_mobile::copy_sensitive(&app,&text);
            }
            #[cfg(feature="android-v15-full")]
            Call::Core(super::full_ipc::Command::AiPreview{target,intent})=>{
                let epoch=crate::full_mobile::preview_epoch(&app)?;
                api.reflection.preview(&api.owner,target,intent,epoch).await
            }
            #[cfg(feature="android-v15-full")]
            Call::Core(super::full_ipc::Command::AiSend{token,confirmed:true})=>api.reflection.send(&api.owner,&app,&token).await,
            #[cfg(feature="android-v15-full")]
            Call::Core(super::full_ipc::Command::AiDecision{token,skip,confirmed:true})=>{
                api.reflection.decide(&api.owner,&token,&crate::full_mobile::epoch(&app)?,skip).await
            }
            #[cfg(feature="android-v15-full")]
            Call::Core(super::full_ipc::Command::AiAdopt{token,selected})=>{
                api.reflection.adopt(&token,&crate::full_mobile::epoch(&app)?,selected).await
            }
            #[cfg(feature="android-v15-full")]
            Call::Core(super::full_ipc::Command::AiRetain{token,title,body,category,confirmed:true})=>{
                api.reflection.retain(&api.owner,&token,&crate::full_mobile::epoch(&app)?,title,body,&category).await
            }
            #[cfg(feature="android-v15-full")]
            Call::Core(super::full_ipc::Command::AiSave{token,answer,confirmed:true})=>{
                let epoch=crate::full_mobile::epoch(&app)?;
                api.reflection.save(&api.owner,&token,&epoch,answer).await
            }
            #[cfg(feature="android-v15-full")]
            Call::Core(super::full_ipc::Command::Export{at,digest,confirmed:true})=>{
                let doc=api.snapshot(Some((&at,&digest))).await.map_err(public_error)?;
                return crate::full_mobile::document(&app,doc);
            }
            #[cfg(feature="android-v15-full")]
            Call::Core(r)=>r.run(&api).await,
            Call::Storage=>api.ready().await,
            Call::Moments(n,c)=>api.moments(n,c.as_deref()).await,
            Call::Moment(id,r)=>api.moment(&id,r.as_deref()).await,
            Call::Understandings(n,c)=>api.understandings(n,c.as_deref()).await,
            Call::Understanding(id,r)=>api.understanding(&id,r.as_deref()).await,
            Call::ByMoment(id)=>api.by_moment(&id).await,
            Call::Begin(r)=>api.begin(r).await,
            Call::Abandon(h)=>api.abandon(&h).await.map(|_|Value::Null),
            Call::Submit(h,r)=>api.submit(&h,r).await,
            Call::Status(op)=>api.status(&op).await,
            Call::Operations=>api.operations().await,
            Call::Resolve(op)=>api.resolve(&op).await,
            Call::Acknowledge(op,confirmed)=>api.acknowledge(&op,confirmed).await,
        };
        result.map_err(public_error)
    })).await?
}
#[cfg(feature="android-v15-full")]
#[tauri::command]
pub(crate) async fn v15_core(window: WebviewWindow,state:State<'_,Arc<AndroidState>>, request:super::full_ipc::Command)->Result<Value,String>{
    dispatch(window,state.inner().clone(),Call::Core(request)).await
}

#[cfg(feature="android-v15-understanding-a")]
#[tauri::command]
pub(crate) async fn v15_a_storage_status(window: WebviewWindow, state: State<'_,Arc<AndroidState>>) -> Result<Value,String> {
    dispatch(window,state.inner().clone(),Call::Storage).await
}
#[cfg(feature="android-v15-understanding-a")]
#[tauri::command]
pub(crate) async fn v15_a_moment_list(window: WebviewWindow, state: State<'_,Arc<AndroidState>>, limit: Option<usize>, cursor: Option<String>) -> Result<Value,String> {
    dispatch(window,state.inner().clone(),Call::Moments(limit.unwrap_or(10),cursor)).await
}
#[cfg(feature="android-v15-understanding-a")]
#[tauri::command]
pub(crate) async fn v15_a_moment_get(window: WebviewWindow, state: State<'_,Arc<AndroidState>>, id: String, revision: Option<String>) -> Result<Value,String> {
    dispatch(window,state.inner().clone(),Call::Moment(id,revision)).await
}
#[cfg(feature="android-v15-understanding-a")]
#[tauri::command]
pub(crate) async fn v15_a_understanding_list(window: WebviewWindow, state: State<'_,Arc<AndroidState>>, limit: Option<usize>, cursor: Option<String>) -> Result<Value,String> {
    dispatch(window,state.inner().clone(),Call::Understandings(limit.unwrap_or(10),cursor)).await
}
#[cfg(feature="android-v15-understanding-a")]
#[tauri::command]
pub(crate) async fn v15_a_understanding_get(window: WebviewWindow, state: State<'_,Arc<AndroidState>>, id: String, revision: Option<String>) -> Result<Value,String> {
    dispatch(window,state.inner().clone(),Call::Understanding(id,revision)).await
}
#[cfg(feature="android-v15-understanding-a")]
#[tauri::command]
pub(crate) async fn v15_a_understanding_by_moment(window: WebviewWindow, state: State<'_,Arc<AndroidState>>, id: String) -> Result<Value,String> {
    dispatch(window,state.inner().clone(),Call::ByMoment(id)).await
}
#[cfg(feature="android-v15-understanding-a")]
#[tauri::command]
pub(crate) async fn v15_a_begin_edit(window: WebviewWindow, state: State<'_,Arc<AndroidState>>, request: Input) -> Result<Value,String> {
    dispatch(window,state.inner().clone(),Call::Begin(request)).await
}
#[cfg(feature="android-v15-understanding-a")]
#[tauri::command]
pub(crate) async fn v15_a_abandon_edit(window: WebviewWindow, state: State<'_,Arc<AndroidState>>, handle: String) -> Result<Value,String> {
    dispatch(window,state.inner().clone(),Call::Abandon(handle)).await
}
#[cfg(feature="android-v15-understanding-a")]
#[tauri::command]
pub(crate) async fn v15_a_submit(window: WebviewWindow, state: State<'_,Arc<AndroidState>>, handle: String, request: Input) -> Result<Value,String> {
    dispatch(window,state.inner().clone(),Call::Submit(handle,request)).await
}
#[cfg(feature="android-v15-understanding-a")]
#[tauri::command]
pub(crate) async fn v15_a_operation_status(window: WebviewWindow, state: State<'_,Arc<AndroidState>>, op_id: String) -> Result<Value,String> {
    dispatch(window,state.inner().clone(),Call::Status(op_id)).await
}
#[cfg(feature="android-v15-understanding-a")]
#[tauri::command]
pub(crate) async fn v15_a_operation_list(window: WebviewWindow, state: State<'_,Arc<AndroidState>>) -> Result<Value,String> {
    dispatch(window,state.inner().clone(),Call::Operations).await
}
#[cfg(feature="android-v15-understanding-a")]
#[tauri::command]
pub(crate) async fn v15_a_resolve_pending(window: WebviewWindow, state: State<'_,Arc<AndroidState>>, op_id: String, confirmed: bool) -> Result<Value,String> {
    if !confirmed { return Err("a_confirmation_required".into()); }
    dispatch(window,state.inner().clone(),Call::Resolve(op_id)).await
}
#[cfg(feature="android-v15-understanding-a")]
#[tauri::command]
pub(crate) async fn v15_a_acknowledge_operation(window: WebviewWindow, state: State<'_,Arc<AndroidState>>, op_id: String, confirmed: bool) -> Result<Value,String> {
    dispatch(window,state.inner().clone(),Call::Acknowledge(op_id,confirmed)).await
}
