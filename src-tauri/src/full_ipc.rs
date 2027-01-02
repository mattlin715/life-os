//! The Core WebView has exactly one closed, typed data command.
use super::{
    api::{Api, Input},
    *,
};
#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Command {
    StorageStatus {},
    Comparison { request: compare::Command },
    ComparisonSend { token:String, confirmed:bool },
    Local {},
    Inspect {},
    ListTags {},
    FilterTerms {
        id: String,
        revision: String,
    },
    MatchTerms {
        terms: Vec<filters::Term>,
    },
    Answers {
        target: reflection::Target,
    },
    AiCancel {
        token: String,
    },
    #[cfg(any(test, target_os = "android"))]
    AiPreview {
        target: reflection::Target,
        intent: reflection::Intent,
    },
    #[cfg(any(test, target_os = "android"))]
    AiDecision {
        token: String,
        skip: bool,
        confirmed: bool,
    },
    #[cfg(target_os = "android")]
    AiSend {
        token: String,
        confirmed: bool,
    },
    #[cfg(target_os = "android")]
    AiAdopt {
        token: String,
        selected: bool,
    },
    #[cfg(any(test, target_os = "android"))]
    AiRetain {
        token: String,
        title: Option<String>,
        body: String,
        category: String,
        confirmed: bool,
    },
    #[cfg(any(test, target_os = "android"))]
    AiSave {
        token: String,
        answer: String,
        confirmed: bool,
    },
    #[cfg(target_os = "android")]
    Export {
        at: String,
        digest: String,
        confirmed: bool,
    },
    #[cfg(target_os = "android")]
    CopySensitive {
        text: String,
        confirmed: bool,
    },
    #[cfg(target_os = "android")]
    Credential {
        action: crate::full_mobile::Action,
    },
    MomentList {
        limit: usize,
        cursor: Option<String>,
    },
    MomentGet {
        id: String,
        revision: Option<String>,
    },
    UnderstandingList {
        limit: usize,
        cursor: Option<String>,
    },
    UnderstandingGet {
        id: String,
        revision: Option<String>,
    },
    UnderstandingByMoment {
        id: String,
    },
    BeginEdit {
        request: Input,
    },
    AbandonEdit {
        handle: String,
    },
    Submit {
        handle: String,
        request: Input,
    },
    OperationStatus {
        #[serde(rename = "opId")]
        op_id: String,
    },
    OperationList {},
    ResolvePending {
        #[serde(rename = "opId")]
        op_id: String,
        confirmed: bool,
    },
    AcknowledgeOperation {
        #[serde(rename = "opId")]
        op_id: String,
        confirmed: bool,
    },
}
impl Command {
    pub(super) async fn run(self, api: &Api) -> Result<Value, MigrationError> {
        match self {
            Self::StorageStatus {} => api.ready().await,
            #[cfg(all(test,not(target_os="android")))]
            Self::Comparison{request}=>api.comparison.run(&api.owner,request,"offline-lease").await,
            #[cfg(all(test,not(target_os="android")))]
            Self::ComparisonSend{token,confirmed:true}=>api.comparison.example(&api.owner,&token).await,
            #[cfg(all(test, not(target_os = "android")))]
            Self::AiPreview { target, intent } => {
                api.reflection
                    .preview(&api.owner, target, intent, "offline-lease".into())
                    .await
            }
            #[cfg(all(test, not(target_os = "android")))]
            Self::AiDecision {
                token,
                skip,
                confirmed: true,
            } => {
                api.reflection
                    .decide(&api.owner, &token, "offline-lease", skip)
                    .await
            }
            // The browser fixture can retain only a confirmed question that
            // was issued under its offline lease. Android checks its own epoch.
            #[cfg(all(test, not(target_os = "android")))]
            Self::AiSave { token, answer, confirmed: true } => {
                api.reflection.save(&api.owner, &token, "offline-lease", answer).await
            }
            #[cfg(all(test, not(target_os = "android")))]
            Self::AiRetain { token, title, body, category, confirmed: true } if category == "reference" => {
                api.reflection.retain(&api.owner, &token, "offline-lease", title, body, &category).await
            }
            Self::Answers { target } => reflection::answers(&api.owner, target).await,
            Self::AiCancel { token } => {
                api.reflection.cancel(Some(&token)).await;
                Ok(Value::Null)
            }
            Self::ListTags {} => filters::tags(&api.owner).await,
            Self::FilterTerms { id, revision } => filters::read(&api.owner, &id, &revision).await,
            Self::MatchTerms { terms } => filters::matching(&api.owner, &terms).await,
            Self::Inspect {} => api.snapshot(None).await,
            Self::Local {} => api.local().await,
            Self::MomentList { limit, cursor } => api.moments(limit, cursor.as_deref()).await,
            Self::MomentGet { id, revision } => api.moment(&id, revision.as_deref()).await,
            Self::UnderstandingList { limit, cursor } => {
                api.understandings(limit, cursor.as_deref()).await
            }
            Self::UnderstandingGet { id, revision } => {
                api.understanding(&id, revision.as_deref()).await
            }
            Self::UnderstandingByMoment { id } => api.by_moment(&id).await,
            Self::BeginEdit { request } => api.begin(request).await,
            Self::AbandonEdit { handle } => api.abandon(&handle).await.map(|_| Value::Null),
            Self::Submit { handle, request } => {
                api.comparison.clear().await;
                api.reflection.cancel(None).await;
                api.submit(&handle, request).await
            }
            Self::OperationStatus { op_id } => api.status(&op_id).await,
            Self::OperationList {} => api.operations().await,
            Self::ResolvePending {
                op_id,
                confirmed: true,
            } => api.resolve(&op_id).await,
            Self::AcknowledgeOperation {
                op_id,
                confirmed: true,
            } => api.acknowledge(&op_id, true).await,
            _ => Err(fail("core_confirmation_required")),
        }
    }
}
