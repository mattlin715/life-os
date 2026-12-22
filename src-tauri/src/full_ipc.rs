//! The Core WebView has exactly one closed, typed data command.
use super::{
    api::{Api, Input},
    *,
};
#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Command {
    StorageStatus {},
    Local {},
    Inspect {},
    #[cfg(target_os = "android")]
    Export {
        at: String,
        digest: String,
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
            Self::Submit { handle, request } => api.submit(&handle, request).await,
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
