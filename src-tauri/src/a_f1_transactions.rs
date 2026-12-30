use super::experience_write::{
    ExperienceWriteContext, ExperienceWriteFailurePoint, ExperienceWriteInput,
    ExperienceWriteStatus,
};
use super::*;
use std::collections::HashMap;
use tokio::sync::watch;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum SourceChoice {
    Add {
        source: String,
        revision: String,
        role: String,
    },
    Keep(i64),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Request {
    #[cfg(feature="android-v15-full")]
    Local(local::Change),
    #[cfg(feature="android-v15-full")]
    Reflection(reflection::Write),
    #[cfg(feature="android-v15-full")]
    Compare(Box<compare::Write>),
    #[cfg(feature="android-v15-full")]
    Adopt(Box<compare::Adoption>,Box<Request>),
    #[cfg(feature="android-v15-full")]
    Named { title: Option<String>, base: Box<Request> },
    Create {
        title: Option<String>,
        body: String,
        sources: Vec<SourceChoice>,
    },
    Revise {
        id: String,
        expected: String,
        title: Option<String>,
        body: String,
        sources: Vec<SourceChoice>,
    },
    DeleteUnderstanding {
        id: String,
        expected: String,
    },
    Moment {
        content: String,
    },
    LinkedMoment {
        content: String,
        understanding: String,
        expected: String,
    },
    CorrectMoment {
        id: String,
        expected: String,
        content: String,
    },
    DeleteMoment {
        id: String,
        expected: String,
    },
}
impl Request {
    fn binding(&self) -> (String, String, String) {
        let (kind, id, expected) = match self {
            #[cfg(feature="android-v15-full")]
            Self::Compare(change)=>return change.binding(),
            #[cfg(feature="android-v15-full")]
            Self::Adopt(_,base)=>return base.binding(),
            #[cfg(feature="android-v15-full")]
            Self::Reflection(change)=>return change.binding(),
            #[cfg(feature="android-v15-full")]
            Self::Local(change)=>return change.binding(),
            #[cfg(feature="android-v15-full")]
            Self::Named{title,base}=>{
                let (kind,id,expected)=base.binding();
                return (kind,id,sha256_hex(serde_json::to_string(&(expected,title)).unwrap().as_bytes()))
            }
            Self::Create { .. } => ("u_create", "", ""),
            Self::Revise { id, expected, .. } => ("u_revise", id.as_str(), expected.as_str()),
            Self::DeleteUnderstanding { id, expected } => {
                ("u_delete", id.as_str(), expected.as_str())
            }
            Self::Moment { .. } => ("moment_create", "", ""),
            Self::LinkedMoment {
                understanding,
                expected,
                ..
            } => (
                "moment_create_linked",
                understanding.as_str(),
                expected.as_str(),
            ),
            Self::CorrectMoment { id, expected, .. } => {
                ("moment_correct", id.as_str(), expected.as_str())
            }
            Self::DeleteMoment { id, expected } => {
                ("moment_delete", id.as_str(), expected.as_str())
            }
        };
        (kind.into(), id.into(), expected.into())
    }
}
#[derive(Clone, Debug)]
pub(super) struct Handle {
    generation: String,
    nonce: String,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ReceiptView {
    pub(super) op_id: String,
    pub(super) state: String,
    pub(super) result_id: Option<String>,
    pub(super) revision: Option<String>,
}
pub(super) struct OperationRecord {
    pub(super) view: ReceiptView,
    pub(super) kind: String,
    pub(super) prepared_at: String,
    pub(super) settled_at: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Ref {
    pub(super) ordinal: i64,
    pub(super) role: String,
    pub(super) state: String,
    pub(super) source: Option<String>,
    pub(super) revision: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Understanding {
    pub(super) id: String,
    pub(super) revision: String,
    pub(super) seq: i64,
    #[cfg(feature="android-v15-full")]
    pub(super) author:String,
    #[cfg(feature="android-v15-full")]
    pub(super) references:Vec<Value>,
    pub(super) created_at: String,
    pub(super) saved_at: String,
    pub(super) predecessor: Option<String>,
    pub(super) title: Option<String>,
    pub(super) body: String,
    pub(super) refs: Vec<Ref>,
}
#[derive(Clone)]
pub(super) struct Cursor {
    pub(super) profile: String,
    pub(super) scope: String,
    pub(super) saved: String,
    pub(super) id: String,
}
type SharedResult = Result<ReceiptView, String>;
struct Entry {
    binding: (String, String, String),
    preview: String,
    flight: Option<(Request, watch::Receiver<Option<SharedResult>>)>,
}
#[derive(Default)]
pub(super) struct ProcessState {
    entries: HashMap<String, Entry>,
    active_op: Option<String>,
    unknown_op: Option<String>,
    // RAM-only exact postimage. Never receipt payload or replay material.
    expected_commit: Option<(String, String)>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Fault {
    None,
    AfterP,
    AfterCreate,
    AfterScrub,
    DuringCoreDelete,
    BeforeCommit,
    AfterCommitAck,
    CrashAfterP,
    CrashBeforeCommit,
    CrashAfterCommit,
    CommitOutcomeUnknown,
}

// Controlled observation/fault boundary for synthetic regressions only.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Boundary {
    AfterPending,
    AfterCommit,
}

async fn preview(c: &mut SqliteConnection, request: &Request) -> Result<String, MigrationError> {
    Ok(preview_with_impact(c, request).await?.0)
}

#[derive(Clone, Debug, serde::Serialize)]
pub(super) struct DeleteImpact {
    pub(super) revisions: usize,
    pub(super) source_references: usize,
    pub(super) followups: usize,
    pub(super) receipts: usize,
    pub(super) artifacts: usize,
    pub(super) historical_dependencies: usize,
}

async fn preview_with_impact(c: &mut SqliteConnection, request: &Request) -> Result<(String, Option<DeleteImpact>), MigrationError> {
    let mut values = Vec::new();
    match request {
        Request::Revise{expected,..}=>{
            values.push(sqlx::query_scalar::<_,String>("SELECT json_group_array(json_array(s.ordinal,s.role,s.state,s.source_id,s.source_revision_id,h.current_revision_id,h.lifecycle_state)) FROM a_understanding_revision_sources s LEFT JOIN source_heads h ON h.id=s.source_id WHERE s.understanding_revision_id=? ORDER BY s.ordinal")
                .bind(expected).fetch_one(&mut *c).await.map_err(sql_fail)?);
        }
        Request::DeleteMoment{id,..}=>{
            for query in [
                "SELECT json_group_array(json_array(understanding_revision_id,ordinal,role,source_revision_id)) FROM (SELECT * FROM a_understanding_revision_sources WHERE source_id=? ORDER BY understanding_revision_id,ordinal)",
                "SELECT json_group_array(json_array(id,understanding_id,target_revision_id)) FROM (SELECT * FROM a_understanding_followup_links WHERE moment_id=? ORDER BY id)",
                "SELECT json_group_array(json_array(op_id,result_revision_id)) FROM (SELECT * FROM a_operation_receipts WHERE result_id=? ORDER BY op_id)",
                "SELECT json_group_array(json_array(id,current_revision_id,artifact_kind,lifecycle_state,eligibility_state)) FROM (SELECT * FROM artifact_heads WHERE source_id=? ORDER BY id)",
                "SELECT json_group_array(json_array(historical_artifact_id,source_artifact_id,source_revision)) FROM (SELECT * FROM historical_artifact_dependencies WHERE source_entry_id=? ORDER BY historical_artifact_id,source_artifact_id)",
            ] {values.push(sqlx::query_scalar::<_,String>(query).bind(id).fetch_one(&mut *c).await.map_err(sql_fail)?)}
        }
        Request::DeleteUnderstanding{id,..}=>{
            for query in [
                "SELECT json_group_array(json_array(id,seq,predecessor_id)) FROM (SELECT * FROM a_understanding_revisions WHERE understanding_id=? ORDER BY seq)",
                "SELECT json_group_array(json_array(s.understanding_revision_id,s.ordinal,s.role,s.state,s.source_id,s.source_revision_id)) FROM a_understanding_revision_sources s JOIN a_understanding_revisions r ON r.id=s.understanding_revision_id WHERE r.understanding_id=? ORDER BY r.seq,s.ordinal",
                "SELECT json_group_array(json_array(id,moment_id,target_revision_id)) FROM (SELECT * FROM a_understanding_followup_links WHERE understanding_id=? ORDER BY id)",
                "SELECT json_group_array(json_array(op_id,result_revision_id)) FROM (SELECT * FROM a_operation_receipts WHERE result_id=? ORDER BY op_id)",
            ] {values.push(sqlx::query_scalar::<_,String>(query).bind(id).fetch_one(&mut *c).await.map_err(sql_fail)?)}
        }
        _=>{}
    }
    #[cfg(feature="android-v15-full")]
    if matches!(request, Request::DeleteMoment{..}|Request::DeleteUnderstanding{..}|Request::Named{..}|Request::CorrectMoment{..}|Request::Local(_)|Request::Revise{..}|Request::Compare(_)|Request::Adopt(..)) {
        values.push(local::manifest(c).await?);
    }
    // Only in RAM; never written to a receipt/log. Counts and identifiers bind the confirmed deletion scope.
    let len = |index: usize| -> Result<usize, MigrationError> {
        serde_json::from_str::<Vec<serde_json::Value>>(&values[index])
            .map(|v| v.len()).map_err(|_| fail("a_preview_encode"))
    };
    #[cfg(feature="android-v15-full")]
    let additional=if let Request::DeleteMoment{id,..}=request{
        sqlx::query_scalar::<_,i64>("SELECT count(DISTINCT r.record) FROM core_revisions r JOIN core_inputs m ON m.revision=r.id JOIN source_revisions s ON s.id=m.source_revision WHERE s.source_id=?").bind(id).fetch_one(&mut *c).await.map_err(sql_fail)? as usize
    }else{0};
    #[cfg(not(feature="android-v15-full"))]
    let additional=0;
    let impact = match request {
        Request::DeleteMoment { .. } => Some(DeleteImpact { revisions: 0, source_references: len(0)?, followups: len(1)?, receipts: len(2)?, artifacts: len(3)?+additional, historical_dependencies: len(4)? }),
        Request::DeleteUnderstanding { .. } => Some(DeleteImpact { revisions: len(0)?, source_references: len(1)?, followups: len(2)?, receipts: len(3)?, artifacts: 0, historical_dependencies: 0 }),
        _ => None,
    };
    Ok((sha256_hex(
        serde_json::to_string(&values)
            .map_err(|_| fail("a_preview_encode"))?
            .as_bytes(),
    ), impact))
}
impl Owner {
    fn check_clean(&self) -> Result<(), MigrationError> {
        if self.poisoned.load(Ordering::SeqCst) {
            return Err(fail("a_owner_preserved"));
        }
        if preflight(&self.profile)? {
            return Err(fail("a_connection_requires_clean"));
        }
        Ok(())
    }
    async fn open_connection(&self, read_only: bool) -> Result<HostConnection<'_>, MigrationError> {
        self.check_clean()?;
        self.sqlite_opens.fetch_add(1, Ordering::SeqCst);
        Ok(open(&self.profile.root.join(DB), read_only)
            .await?
            .bind_owner(self))
    }
    pub(super) async fn read_connection(&self) -> Result<HostConnection<'_>, MigrationError> {
        if self.poisoned.load(Ordering::SeqCst) {
            return Err(fail("a_owner_preserved"));
        }
        if preflight(&self.profile)? {
            return Err(fail("a_read_requires_clean"));
        }
        let mut c = self.open_connection(true).await?;
        // Keep S3 and the requested multi-query read on one normal-locking
        // read-only snapshot; a concurrent deletion cannot split its graph.
        raw_sql("BEGIN").execute(&mut *c).await.map_err(sql_fail)?;
        verify_all(&mut c, &self.profile.receipt).await?;
        Ok(c)
    }
    pub(super) async fn begin(&self, request: &Request) -> Result<Handle, MigrationError> {
        self.begin_with_impact(request).await.map(|v| v.0)
    }
    pub(super) async fn begin_with_impact(&self, request: &Request) -> Result<(Handle, Option<DeleteImpact>), MigrationError> {
        let mut c = self.read_connection().await?;
        check_target(&mut c, request).await?;
        let (preview, impact) = preview_with_impact(&mut c, request).await?;
        c.close().await.map_err(sql_fail)?;
        let nonce = random_id("")?;
        self.state.lock().await.entries.insert(
            nonce.clone(),
            Entry {
                binding: request.binding(),
                preview,
                flight: None,
            },
        );
        Ok((Handle {
            generation: self.generation.clone(),
            nonce,
        }, impact))
    }
    pub(super) async fn abandon(&self, handle: &Handle) -> Result<(), MigrationError> {
        if handle.generation != self.generation {
            return Err(fail("a_invalid_handle"));
        }
        let mut state = self.state.lock().await;
        let entry = state
            .entries
            .get(&handle.nonce)
            .ok_or_else(|| fail("a_invalid_handle"))?;
        if entry.flight.is_some() {
            return Err(fail("a_handle_submitting"));
        }
        state.entries.remove(&handle.nonce);
        Ok(())
    }
    pub(super) async fn submit_by_op_id(&self, _: &str) -> Result<ReceiptView, MigrationError> {
        Err(fail("a_op_id_is_read_only"))
    }
    pub(super) async fn submit(
        &self,
        handle: &Handle,
        request: Request,
        at: &str,
        fault: Fault,
    ) -> Result<ReceiptView, MigrationError> {
        self.submit_with_hook(handle, request, at, fault, |_, _| async {})
            .await
    }
    pub(super) async fn submit_with_hook<F, Fut>(
        &self,
        handle: &Handle,
        request: Request,
        at: &str,
        fault: Fault,
        mut hook: F,
    ) -> Result<ReceiptView, MigrationError>
    where
        F: FnMut(Boundary, String) -> Fut,
        Fut: std::future::Future<Output = ()>,
    {
        if self.poisoned.load(Ordering::SeqCst) {
            return Err(fail("a_owner_preserved"));
        }
        if handle.generation != self.generation || !time_ok(at) {
            return Err(fail("a_invalid_handle"));
        }
        let mut state = self.state.lock().await;
        let entry = state
            .entries
            .get_mut(&handle.nonce)
            .ok_or_else(|| fail("a_invalid_handle"))?;
        if entry.binding != request.binding() {
            return Err(fail("a_handle_intent_mismatch"));
        }
        if let Some((frozen, receiver)) = &entry.flight {
            if *frozen != request {
                return Err(fail("a_handle_input_mismatch"));
            }
            let mut receiver = receiver.clone();
            drop(state);
            loop {
                if let Some(result) = receiver.borrow().clone() {
                    return result.map_err(|s| fail(&s));
                }
                receiver.changed().await.map_err(|_| fail("a_unknown"))?;
            }
        }
        let confirmed_preview = entry.preview.clone();
        let (sender, receiver) = watch::channel(None);
        entry.flight = Some((request.clone(), receiver));
        drop(state);
        // Serialize *all* SQLite connections under this already-held OS owner.
        let _execution = self.execution.lock().await;
        let blocked = { self.state.lock().await.unknown_op.is_some() };
        let result = if blocked {
            Err(fail("a_unknown_preserved"))
        } else {
            self.execute(request, at, fault, &confirmed_preview, &mut hook)
                .await
        };
        let shared = result.as_ref().cloned().map_err(|e| e.code.clone());
        let mut state = self.state.lock().await;
        if result.is_err() && state.active_op.is_some() {
            state.unknown_op = state.active_op.clone()
        }
        // Waiters already own the result receiver. Completed handles and their
        // frozen payload are reclaimed rather than retained as a replay cache.
        state.entries.remove(&handle.nonce);
        state.active_op = None;
        sender.send_replace(Some(shared));
        result
    }
    async fn execute<F, Fut>(
        &self,
        request: Request,
        at: &str,
        fault: Fault,
        confirmed_preview: &str,
        hook: &mut F,
    ) -> Result<ReceiptView, MigrationError>
    where
        F: FnMut(Boundary, String) -> Fut,
        Fut: std::future::Future<Output = ()>,
    {
        if preflight(&self.profile)? {
            return Err(fail("a_mutation_requires_clean"));
        }
        let mut c = self.open_connection(false).await?;
        verify_all(&mut c, &self.profile.receipt).await?;
        let op = random_id("ua_")?;
        let kind = request.binding().0;
        self.check_clean()?;
        raw_sql("BEGIN IMMEDIATE")
            .execute(&mut *c)
            .await
            .map_err(sql_fail)?;
        let prepare=async {
            verify_all(&mut c,&self.profile.receipt).await?;
            if count(&mut c,"SELECT COUNT(*) FROM a_operation_receipts WHERE state='pending'").await?!=0 {return Err(fail("a_pending_preserved"))}
            if count(&mut c,"SELECT COUNT(*) FROM a_operation_receipts").await?>=64 {return Err(fail("a_receipt_capacity"))}
            sqlx::query("INSERT INTO a_operation_receipts(op_id,kind,state,prepared_at,result_removed) VALUES (?,?,'pending',?,0)")
                .bind(&op).bind(&kind).bind(at).execute(&mut *c).await.map_err(sql_fail)?;Ok(())
        }.await;
        if let Err(e) = prepare {
            let _ = raw_sql("ROLLBACK").execute(&mut *c).await;
            return Err(e);
        }
        // An uncertain Tx P must never start Tx E. Closing the handle preserves whatever SQLite made durable.
        self.state.lock().await.active_op = Some(op.clone());
        raw_sql("COMMIT")
            .execute(&mut *c)
            .await
            .map_err(|_| fail("a_prepare_unknown"))?;
        if fault == Fault::CrashAfterP {
            #[cfg(all(target_os = "android", feature = "android-a-platform-proof"))]
            super::platform_proof::crash_checkpoint("Tx P committed, before controlled SIGABRT");
            std::process::abort()
        }
        if fault == Fault::AfterP {
            c.close().await.map_err(sql_fail)?;
            return Err(fail("a_injected_after_p_unknown"));
        }
        c.close().await.map_err(sql_fail)?;
        hook(Boundary::AfterPending, op.clone()).await;
        let mut c = self.open_connection(false).await?;
        if fault == Fault::CrashBeforeCommit {
            // Test-only pager pressure, not a recovery-open setting. Force a real rollback journal spill.
            raw_sql("PRAGMA cache_size=1; PRAGMA cache_spill=ON")
                .execute(&mut *c)
                .await
                .map_err(sql_fail)?;
        }
        self.check_clean()?;
        raw_sql("BEGIN IMMEDIATE")
            .execute(&mut *c)
            .await
            .map_err(sql_fail)?;
        let effect=async {
            check_target(&mut c,&request).await?;
            if preview(&mut c,&request).await?!=confirmed_preview{return Err(fail("a_stale_preview"))}
            let pending:Option<String>=sqlx::query_scalar("SELECT kind FROM a_operation_receipts WHERE op_id=? AND state='pending'")
                .bind(&op).fetch_optional(&mut *c).await.map_err(sql_fail)?;
            if pending!=Some(kind.clone()){return Err(fail("a_pending_mismatch"))}
            let context=ExperienceWriteContext{occurred_at:at,guard_token:&op,failure_point:ExperienceWriteFailurePoint::None};
            let mut core=super::core(self,&mut c,&self.profile.receipt,&context).await?;
            let result=apply(&mut core,&request,&context,fault).await?;
            #[cfg(feature="android-v15-full")]
            compare::invalidate(core.connection_for_a()).await?;
            drop(core);
            experience_write::remove_guard(&mut c,&context).await?;
            let updated=sqlx::query("UPDATE a_operation_receipts SET state='committed',settled_at=?,result_kind=?,result_id=?,result_revision_id=? WHERE op_id=? AND state='pending'")
                .bind(at).bind(&result.0).bind(&result.1).bind(&result.2).bind(&op).execute(&mut *c).await.map_err(sql_fail)?;
            if updated.rows_affected()!=1{return Err(fail("a_receipt_cas"))}
            verify_all(&mut c,&self.profile.receipt).await?;
            if fault==Fault::BeforeCommit{return Err(fail("a_injected_before_commit"))}
            if fault==Fault::CrashBeforeCommit {
                #[cfg(all(target_os = "android", feature = "android-a-platform-proof"))]
                super::platform_proof::crash_checkpoint("Tx E verified, before COMMIT and controlled SIGABRT");
                std::process::abort()
            }
            effect_manifest(&mut c).await
        }.await;
        let expected = match effect {
            Ok(expected) => expected,
            Err(e) => {
                if raw_sql("ROLLBACK").execute(&mut *c).await.is_err() {
                    return Err(fail("a_rollback_unknown"));
                }
                c.close().await.map_err(sql_fail)?;
                self.settle_not_applied(&op, at).await?;
                self.state.lock().await.active_op = None;
                return Err(e);
            }
        };
        self.state.lock().await.expected_commit = Some((op.clone(), expected));
        let unknown_commit = raw_sql("COMMIT").execute(&mut *c).await.is_err()
            || fault == Fault::CommitOutcomeUnknown;
        c.close()
            .await
            .map_err(|_| fail("a_commit_close_unknown"))?;
        hook(Boundary::AfterCommit, op.clone()).await;
        if unknown_commit {
            // Reconcile without replay. The status gate may still reject/return unknown.
            let view = self
                .status(&op)
                .await
                .map_err(|_| fail("a_commit_readback_unknown"))?;
            return if view.state.starts_with("committed_") {
                Ok(view)
            } else {
                Err(fail("a_commit_unknown"))
            };
        }
        if fault == Fault::CrashAfterCommit {
            #[cfg(all(target_os = "android", feature = "android-a-platform-proof"))]
            super::platform_proof::crash_checkpoint("Tx E committed and connection closed, before ACK and controlled SIGABRT");
            std::process::abort()
        }
        if fault == Fault::AfterCommitAck {
            return Err(fail("a_ack_lost_unknown"));
        }
        self.status(&op)
            .await
            .map_err(|_| fail("a_commit_readback_unknown"))
    }
    pub(super) async fn status(&self, op: &str) -> Result<ReceiptView, MigrationError> {
        let mut c = self.read_connection().await?;
        self.verify_expected(&mut c, Some(op)).await?;
        let mut result = read_receipt(&mut c, op).await?;
        if result.state == "unknown" && self.state.lock().await.active_op.as_deref() == Some(op) {
            result.state = "in_progress".into()
        }
        c.close().await.map_err(sql_fail)?;
        self.clear_terminal(&result).await;
        Ok(result)
    }
    pub(super) async fn operations(&self) -> Result<Vec<OperationRecord>, MigrationError> {
        let mut c = self.read_connection().await?;
        self.verify_expected(&mut c, None).await?;
        let rows=sqlx::query("SELECT op_id,kind,prepared_at,settled_at FROM a_operation_receipts ORDER BY prepared_at DESC,op_id DESC LIMIT 64")
            .fetch_all(&mut *c).await.map_err(sql_fail)?;
        let mut result = Vec::new();
        for row in rows {
            let id: String = row.get(0);
            let mut view = read_receipt(&mut c, &id).await?;
            let state = self.state.lock().await;
            if view.state == "unknown" && state.active_op.as_deref() == Some(id.as_str()) {
                view.state = "in_progress".into()
            }
            drop(state);
            result.push(OperationRecord {
                view,
                kind: row.get(1),
                prepared_at: row.get(2),
                settled_at: row.get(3),
            });
        }
        c.close().await.map_err(sql_fail)?;
        for record in &result {
            self.clear_terminal(&record.view).await;
        }
        Ok(result)
    }
    async fn verify_expected(
        &self,
        c: &mut SqliteConnection,
        op: Option<&str>,
    ) -> Result<(), MigrationError> {
        let expected = self.state.lock().await.expected_commit.clone();
        if let Some((id, digest)) = expected {
            if op.is_none_or(|op| op == id) && effect_manifest(c).await? != digest {
                return Err(fail("a_commit_effect_unknown"));
            }
        }
        Ok(())
    }
    async fn clear_terminal(&self, view: &ReceiptView) {
        if view.state.starts_with("committed_") || view.state == "not_applied" {
            let mut state = self.state.lock().await;
            if state.unknown_op.as_deref() == Some(&view.op_id) {
                state.unknown_op = None;
            }
            if state
                .expected_commit
                .as_ref()
                .is_some_and(|(op, _)| op == &view.op_id)
            {
                state.expected_commit = None;
            }
        }
    }
    async fn settle_not_applied(&self, op: &str, at: &str) -> Result<(), MigrationError> {
        if self.poisoned.load(Ordering::SeqCst) {
            return Err(fail("a_owner_preserved"));
        }
        if !time_ok(at) {
            return Err(fail("a_timestamp"));
        }
        let mut c = self.open_connection(false).await?;
        verify_all(&mut c, &self.profile.receipt).await?;
        self.check_clean()?;
        raw_sql("BEGIN IMMEDIATE")
            .execute(&mut *c)
            .await
            .map_err(sql_fail)?;
        verify_all(&mut c, &self.profile.receipt).await?;
        let changed=sqlx::query("UPDATE a_operation_receipts SET state='not_applied',settled_at=? WHERE op_id=? AND state='pending'")
            .bind(at).bind(op).execute(&mut *c).await.map_err(sql_fail)?;
        if changed.rows_affected() != 1 {
            return Err(fail("a_pending_required"));
        }
        verify_all(&mut c, &self.profile.receipt).await?;
        raw_sql("COMMIT").execute(&mut *c).await.map_err(sql_fail)?;
        c.close().await.map_err(sql_fail)
    }
    pub(super) async fn resolve_pending(&self, op: &str, at: &str) -> Result<(), MigrationError> {
        let _execution = self.execution.lock().await;
        if self.state.lock().await.active_op.is_some() {
            return Err(fail("a_in_progress"));
        }
        // The OS owner excludes the prior writer; pending + full S3 proves no atomically committed Tx E.
        self.settle_not_applied(op, at).await?;
        let mut state = self.state.lock().await;
        if state.unknown_op.as_deref() == Some(op) {
            state.unknown_op = None
        }
        if state
            .expected_commit
            .as_ref()
            .is_some_and(|(id, _)| id == op)
        {
            state.expected_commit = None;
        }
        Ok(())
    }
    pub(super) async fn acknowledge(
        &self,
        op: &str,
        confirmed: bool,
    ) -> Result<(), MigrationError> {
        let _execution = self.execution.lock().await;
        if !confirmed {
            return Err(fail("a_confirmation_required"));
        }
        if self
            .state
            .lock()
            .await
            .unknown_op
            .as_deref()
            .is_some_and(|id| id != op)
        {
            return Err(fail("a_unknown_preserved"));
        }
        let result = self.status(op).await?;
        if result.state == "unknown" || result.state == "not_found" {
            return Err(fail("a_terminal_required"));
        }
        let mut c = self.open_connection(false).await?;
        verify_all(&mut c, &self.profile.receipt).await?;
        self.check_clean()?;
        sqlx::query("DELETE FROM a_operation_receipts WHERE op_id=? AND state!='pending'")
            .bind(op)
            .execute(&mut *c)
            .await
            .map_err(sql_fail)?;
        c.close().await.map_err(sql_fail)
    }
    pub(super) async fn get(
        &self,
        id: &str,
        revision: Option<&str>,
    ) -> Result<Understanding, MigrationError> {
        let mut c = self.read_connection().await?;
        let u = get(&mut c, id, revision).await?;
        c.close().await.map_err(sql_fail)?;
        Ok(u)
    }
    pub(super) async fn by_moment(&self, id: &str) -> Result<Vec<String>, MigrationError> {
        let mut c = self.read_connection().await?;
        let live: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM source_heads WHERE id=? AND lifecycle_state='active')",
        )
        .bind(id)
        .fetch_one(&mut *c)
        .await
        .map_err(sql_fail)?;
        if !live {
            return Err(fail("a_source_not_found"));
        }
        let result=sqlx::query_scalar("SELECT h.id FROM a_understanding_heads h WHERE EXISTS(SELECT 1 FROM a_understanding_revision_sources s JOIN a_understanding_revisions r ON r.id=s.understanding_revision_id WHERE r.understanding_id=h.id AND s.source_id=? AND s.state='bound') OR EXISTS(SELECT 1 FROM a_understanding_followup_links l WHERE l.understanding_id=h.id AND l.moment_id=?) ORDER BY h.id")
            .bind(id).bind(id).fetch_all(&mut *c).await.map_err(sql_fail)?;
        c.close().await.map_err(sql_fail)?;
        Ok(result)
    }
    pub(super) async fn list(
        &self,
        limit: usize,
        cursor: Option<&Cursor>,
    ) -> Result<(Vec<String>, Option<Cursor>), MigrationError> {
        if !(1..=50).contains(&limit)
            || cursor.is_some_and(|x| {
                x.profile != self.profile.receipt.profile_id || x.scope != "all-understandings"
            })
        {
            return Err(fail("a_cursor_or_limit"));
        }
        let mut c = self.read_connection().await?;
        let (saved, id) = cursor
            .map(|x| (x.saved.as_str(), x.id.as_str()))
            .unwrap_or(("9999", "~"));
        let rows:Vec<(String,String)>=sqlx::query_as("SELECT id,last_saved_at FROM a_understanding_heads WHERE last_saved_at<? OR (last_saved_at=? AND id<?) ORDER BY last_saved_at DESC,id DESC LIMIT ?")
            .bind(saved).bind(saved).bind(id).bind(limit as i64).fetch_all(&mut *c).await.map_err(sql_fail)?;
        c.close().await.map_err(sql_fail)?;
        let cursor = rows.last().map(|(id, saved)| Cursor {
            profile: self.profile.receipt.profile_id.clone(),
            scope: "all-understandings".into(),
            saved: saved.clone(),
            id: id.clone(),
        });
        Ok((rows.into_iter().map(|r| r.0).collect(), cursor))
    }
}

async fn check_target(c: &mut SqliteConnection, request: &Request) -> Result<(), MigrationError> {
    #[cfg(feature="android-v15-full")]
    let request = match request {
        Request::Compare(change)=>return change.check(c).await,
        Request::Adopt(d,base)=>{ d.check(c,base).await?; base.as_ref() },
        Request::Reflection(change)=>return change.check(c).await,
        Request::Local(change)=>return change.check(c).await,
        Request::Named{title,base}=>{
            let body=match base.as_ref(){
                Request::Moment{content}|Request::CorrectMoment{content,..}|Request::LinkedMoment{content,..}=>content,
                _=>return Err(fail("core_invalid_named")),
            };
            // Named moments use source_revision_content, not the fixed
            // 15004 understanding content column. Preserve title semantics.
            if body.trim().is_empty() || body.contains('\0')
                || title.as_ref().is_some_and(|s| !text_ok(s, 256) || s.trim() != s) {
                return Err(fail("a_text_invalid"));
            }
            base.as_ref()
        }
        _=>request,
    };
    let (_, id, expected) = request.binding();
    match request {
        Request::Revise { .. }
        | Request::DeleteUnderstanding { .. }
        | Request::LinkedMoment { .. } => {
            let actual: Option<String> = sqlx::query_scalar(
                "SELECT current_revision_id FROM a_understanding_heads WHERE id=?",
            )
            .bind(&id)
            .fetch_optional(&mut *c)
            .await
            .map_err(sql_fail)?;
            if actual.as_deref() != Some(expected.as_str()) {
                return Err(fail("a_stale_understanding"));
            }
        }
        Request::CorrectMoment { .. } | Request::DeleteMoment { .. } => {
            let actual:Option<String>=sqlx::query_scalar("SELECT current_revision_id FROM source_heads WHERE id=? AND lifecycle_state='active'").bind(&id).fetch_optional(&mut *c).await.map_err(sql_fail)?;
            if actual.as_deref() != Some(expected.as_str()) {
                return Err(fail("a_stale_source"));
            }
        }
        _ => {}
    }
    Ok(())
}
async fn refs(c: &mut SqliteConnection, revision: &str) -> Result<Vec<Ref>, MigrationError> {
    let rows=sqlx::query("SELECT ordinal,role,state,source_id,source_revision_id FROM a_understanding_revision_sources WHERE understanding_revision_id=? ORDER BY ordinal")
        .bind(revision).fetch_all(c).await.map_err(sql_fail)?;
    Ok(rows
        .into_iter()
        .map(|r| Ref {
            ordinal: r.get(0),
            role: r.get(1),
            state: r.get(2),
            source: r.get(3),
            revision: r.get(4),
        })
        .collect())
}
async fn get(
    c: &mut SqliteConnection,
    id: &str,
    revision: Option<&str>,
) -> Result<Understanding, MigrationError> {
    let row=sqlx::query("SELECT r.id,r.seq,c.title,c.body,h.created_at,r.created_at,r.predecessor_id,r.author FROM a_understanding_heads h JOIN a_understanding_revisions r ON r.understanding_id=h.id JOIN a_understanding_revision_content c ON c.revision_id=r.id WHERE h.id=? AND r.id=COALESCE(?,h.current_revision_id)")
        .bind(id).bind(revision).fetch_optional(&mut *c).await.map_err(sql_fail)?.ok_or_else(||fail("a_understanding_not_found"))?;
    let revision: String = row.get(0);
    let refs = refs(c, &revision).await?;
    #[cfg(feature="android-v15-full")]
    let references={
        let rows=sqlx::query("SELECT v.state,v.record_revision,t.text,a.purpose,a.provider,a.model,a.consumed_at,
            (SELECT i.parent_revision FROM core_inputs i WHERE i.revision=v.record_revision AND i.role='answer' AND i.state='bound')
            FROM core_view_links v LEFT JOIN core_revisions r ON v.record_revision=r.id LEFT JOIN core_record_text t ON t.revision=r.id LEFT JOIN core_attempts a ON a.id=r.attempt WHERE v.kind='record' AND v.revision=? ORDER BY v.ordinal")
            .bind(&revision).fetch_all(&mut *c).await.map_err(sql_fail)?;
        let mut items=Vec::new();
        for row in rows{
            if row.get::<String,_>(0)=="removed"{items.push(json!({"state":"removed"}));continue}
            let text=row.try_get::<String,_>(2).map_err(sql_fail)?;
            items.push(json!({"state":"bound","revision":row.get::<String,_>(1),"reference":reflection::reviewed_text(&text)?,
                "answer_revision":row.get::<Option<String>,_>(7),
                "purpose":row.get::<String,_>(3),"provider":row.get::<String,_>(4),"model":row.get::<String,_>(5),"at":row.get::<i64,_>(6)}));
        }
        items
    };
    Ok(Understanding {
        #[cfg(feature="android-v15-full")]
        references,
        id: id.into(),
        revision,
        seq: row.get(1),
        #[cfg(feature="android-v15-full")]
        author:row.get(7),
        created_at: row.get(4),
        saved_at: row.get(5),
        predecessor: row.get(6),
        title: row.get(2),
        body: row.get(3),
        refs,
    })
}
pub(super) async fn resolved_refs(
    c: &mut SqliteConnection,
    choices: &[SourceChoice],
    prior: Option<&str>,
) -> Result<Vec<Ref>, MigrationError> {
    if choices.is_empty() || choices.len() > 32 {
        return Err(fail("a_source_count"));
    }
    let old = if let Some(r) = prior {
        refs(c, r).await?
    } else {
        vec![]
    };
    let mut result = Vec::new();
    let mut starts = 0;
    let mut ids = BTreeSet::new();
    let mut kept = BTreeSet::new();
    for (n, choice) in choices.iter().enumerate() {
        let mut item = match choice {
            SourceChoice::Keep(ordinal) => {
                if !kept.insert(*ordinal) {
                    return Err(fail("a_duplicate_keep"));
                }
                old.iter()
                    .find(|r| r.ordinal == *ordinal)
                    .cloned()
                    .ok_or_else(|| fail("a_invalid_keep"))?
            }
            SourceChoice::Add {
                source,
                revision,
                role,
            } => {
                let found:bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM source_heads h JOIN source_revision_content c ON c.revision_id=h.current_revision_id WHERE h.id=? AND h.current_revision_id=? AND h.lifecycle_state='active')")
                    .bind(source).bind(revision).fetch_one(&mut *c).await.map_err(sql_fail)?;
                if !found || !matches!(role.as_str(), "start" | "later") {
                    return Err(fail("a_source_changed"));
                }
                Ref {
                    ordinal: 0,
                    role: role.clone(),
                    state: "bound".into(),
                    source: Some(source.clone()),
                    revision: Some(revision.clone()),
                }
            }
        };
        if item.role == "start" {
            starts += 1
        }
        if item
            .source
            .as_ref()
            .is_some_and(|id| !ids.insert(id.clone()))
        {
            return Err(fail("a_duplicate_source"));
        }
        item.ordinal = (n + 1) as i64;
        result.push(item);
    }
    if starts > 1
        || (prior.is_none() && (starts != 1 || !result.iter().any(|r| r.state == "bound")))
    {
        return Err(fail("a_start_source"));
    }
    Ok(result)
}
async fn scrub(c: &mut SqliteConnection, id: &str) -> Result<(), MigrationError> {
    sqlx::query("UPDATE a_operation_receipts SET result_kind=NULL,result_id=NULL,result_revision_id=NULL,result_removed=1 WHERE state='committed' AND result_id=?")
        .bind(id).execute(c).await.map_err(sql_fail)?;
    Ok(())
}
async fn apply(
    tx: &mut experience_write::CoreTransaction<'_>,
    request: &Request,
    context: &ExperienceWriteContext<'_>,
    fault: Fault,
) -> Result<(String, Option<String>, Option<String>), MigrationError> {
    #[cfg(feature="android-v15-full")]
    let adoption=if let Request::Adopt(d,..)=request{Some(d)}else{None};
    #[cfg(feature="android-v15-full")]
    let (request, title) = match request {
        Request::Adopt(_,base)=>(base.as_ref(),None),
        Request::Compare(change)=>{
            change.write(tx.connection_for_a()).await?;
            return Ok(("core_ack".into(),None,None))
        }
        Request::Reflection(change)=>{
            change.write(tx.connection_for_a(),context.occurred_at).await?;
            return Ok(("core_ack".into(),None,None))
        }
        Request::Local(change)=>{
            change.write(tx.connection_for_a(),context.occurred_at).await?;
            return Ok(("core_ack".into(),None,None))
        }
        Request::Named{base,title}=>(base.as_ref(),title.as_deref()),
        _=>(request,None),
    };
    let outcome = match request {
        #[cfg(feature="android-v15-full")]
        Request::Adopt(..)|Request::Compare(_)|Request::Reflection(_)|Request::Local(_)|Request::Named{..}=>Err(fail("core_nested_change")),
        Request::Moment { content } | Request::LinkedMoment { content, .. } => {
            let id = random_id("a-moment-")?;
            let input = ExperienceWriteInput {
                id: id.clone(),
                content: content.clone(),
                created_at: context.occurred_at.into(),
                updated_at: context.occurred_at.into(),
            };
            let result = experience_write::apply_create_core(tx, &input, context).await?;
            if fault == Fault::AfterCreate {
                return Err(fail("a_injected_after_create"));
            }
            if let Request::LinkedMoment {
                understanding,
                expected,
                ..
            } = request
            {
                let c = tx.connection_for_a();
                sqlx::query("INSERT INTO a_understanding_followup_links VALUES (?,?,?,?,?)")
                    .bind(random_id("uf_")?)
                    .bind(&id)
                    .bind(understanding)
                    .bind(expected)
                    .bind(context.occurred_at)
                    .execute(c)
                    .await
                    .map_err(sql_fail)?;
            }
            Ok(("source_revision".into(), Some(id), result.revision_id))
        }
        Request::CorrectMoment {
            id,
            expected,
            content,
        } => {
            #[cfg(feature="android-v15-full")]
            reflection::scrub(tx.connection_for_a(),id,false).await?;
            let result = experience_write::apply_update_core(
                tx,
                id,
                expected,
                content,
                &context.occurred_at.to_string(),
                context,
            )
            .await?;
            if result.status != ExperienceWriteStatus::Committed {
                return Err(fail("a_stale_source"));
            }
            Ok((
                "source_revision".into(),
                Some(id.clone()),
                result.revision_id,
            ))
        }
        Request::DeleteMoment { id, expected } => {
            let c = tx.connection_for_a();
            #[cfg(feature="android-v15-full")]
            reflection::scrub(c,id,true).await?;
            #[cfg(feature="android-v15-full")]
            for q in ["DELETE FROM core_titles WHERE revision IN (SELECT id FROM source_revisions WHERE source_id=?)","DELETE FROM core_moment_flags WHERE source=?"] {
                sqlx::query(q).bind(id).execute(&mut *c).await.map_err(sql_fail)?;
            }
            sqlx::query("UPDATE a_understanding_revision_sources SET state='removed',source_id=NULL,source_revision_id=NULL WHERE source_id=?").bind(id).execute(&mut *c).await.map_err(sql_fail)?;
            sqlx::query("DELETE FROM a_understanding_followup_links WHERE moment_id=?")
                .bind(id)
                .execute(&mut *c)
                .await
                .map_err(sql_fail)?;
            scrub(c, id).await?;
            if fault == Fault::AfterScrub {
                return Err(fail("a_injected_after_scrub"));
            }
            let failure = ExperienceWriteContext {
                occurred_at: context.occurred_at,
                guard_token: context.guard_token,
                failure_point: if fault == Fault::DuringCoreDelete {
                    ExperienceWriteFailurePoint::AfterArtifactCascade
                } else {
                    ExperienceWriteFailurePoint::None
                },
            };
            let result = experience_write::apply_delete_core(tx, id, expected, &failure).await?;
            if result.status != ExperienceWriteStatus::Committed {
                return Err(fail("a_stale_source"));
            }
            #[cfg(feature="android-v15-full")]
            sqlx::query("DELETE FROM core_review_events WHERE source_revision IN (SELECT id FROM source_revisions WHERE source_id=?)").bind(id).execute(tx.connection_for_a()).await.map_err(sql_fail)?;
            Ok(("deletion_ack".into(), None, None))
        }
        Request::DeleteUnderstanding { id, .. } => {
            let c = tx.connection_for_a();
            scrub(c, id).await?;
            if fault == Fault::AfterScrub {
                return Err(fail("a_injected_after_scrub"));
            }
            #[cfg(feature="android-v15-full")]
            compare::detach(c,id).await?;
            sqlx::query("DELETE FROM a_understanding_heads WHERE id=?")
                .bind(id).execute(&mut *c).await.map_err(sql_fail)?;
            #[cfg(feature="android-v15-full")]
            reflection::review::after_view_delete(c).await?;
            Ok(("deletion_ack".into(), None, None))
        }
        Request::Create {
            title,
            body,
            sources,
        }
        | Request::Revise {
            title,
            body,
            sources,
            ..
        } => {
            let title = title
                .as_ref()
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty());
            check_text(&title, body)?;
            let c = tx.connection_for_a();
            let (id, previous, seq) = if let Request::Revise { id, expected, .. } = request {
                let seq: i64 = sqlx::query_scalar(
                    "SELECT seq FROM a_understanding_revisions WHERE id=? AND understanding_id=?",
                )
                .bind(expected)
                .bind(id)
                .fetch_one(&mut *c)
                .await
                .map_err(sql_fail)?;
                (id.clone(), Some(expected.clone()), seq + 1)
            } else {
                (random_id("u_")?, None, 1)
            };
            let resolved = resolved_refs(c, sources, previous.as_deref()).await?;
            let revision = random_id("ur_")?;
            if previous.is_none() {
                sqlx::query("INSERT INTO a_understanding_heads VALUES (?,?,?,?)")
                    .bind(&id)
                    .bind(&revision)
                    .bind(context.occurred_at)
                    .bind(context.occurred_at)
                    .execute(&mut *c)
                    .await
                    .map_err(sql_fail)?;
            }
            #[cfg(feature="android-v15-full")]
            let author=adoption.map_or("user",|d|d.author(body));
            #[cfg(not(feature="android-v15-full"))]
            let author="user";
            sqlx::query("INSERT INTO a_understanding_revisions VALUES (?,?,?,?,?,?)")
                .bind(&revision)
                .bind(&id)
                .bind(seq)
                .bind(&previous)
                .bind(author)
                .bind(context.occurred_at)
                .execute(&mut *c)
                .await
                .map_err(sql_fail)?;
            sqlx::query("INSERT INTO a_understanding_revision_content VALUES (?,?,?)")
                .bind(&revision)
                .bind(title)
                .bind(body)
                .execute(&mut *c)
                .await
                .map_err(sql_fail)?;
            for item in resolved {
                sqlx::query("INSERT INTO a_understanding_revision_sources VALUES (?,?,?,?,?,?)")
                    .bind(&revision)
                    .bind(item.ordinal)
                    .bind(item.role)
                    .bind(item.state)
                    .bind(item.source)
                    .bind(item.revision)
                    .execute(&mut *c)
                    .await
                    .map_err(sql_fail)?;
            }
            if let Some(previous) = previous {
                let changed=sqlx::query("UPDATE a_understanding_heads SET current_revision_id=?,last_saved_at=MAX(last_saved_at,?) WHERE id=? AND current_revision_id=?")
                    .bind(&revision).bind(context.occurred_at).bind(&id).bind(previous).execute(&mut *c).await.map_err(sql_fail)?;
                if changed.rows_affected() != 1 {
                    return Err(fail("a_stale_understanding"));
                }
            }
            #[cfg(feature="android-v15-full")]
            if let Some(d)=adoption{ d.attach(c,&revision).await? }
            Ok(("understanding_revision".into(), Some(id), Some(revision)))
        }
    }?;
    #[cfg(feature="android-v15-full")]
    if let Some(name)=title{
        let rev=outcome.2.as_ref().ok_or_else(||fail("core_missing_revision"))?;
        sqlx::query("INSERT INTO core_titles VALUES(?,?)").bind(rev).bind(name).execute(tx.connection_for_a()).await.map_err(sql_fail)?;
    }
    Ok(outcome)
}

async fn effect_manifest(c: &mut SqliteConnection) -> Result<String, MigrationError> {
    // Bind every core/A effect, including exact receipt metadata, in RAM before
    // COMMIT. A shape-valid receipt alone cannot prove this operation's result.
    let mut parts = vec![
        "life-os/a-f1-effect-v1".to_owned(),
        experience_write::operation_manifest(c).await?,
    ];
    #[cfg(feature="android-v15-full")]
    parts.push(local::manifest(c).await?);
    for query in [
        "SELECT json_group_array(json_array(id,current_revision_id,created_at,last_saved_at)) FROM (SELECT * FROM a_understanding_heads ORDER BY id)",
        "SELECT json_group_array(json_array(id,understanding_id,seq,predecessor_id,author,created_at)) FROM (SELECT * FROM a_understanding_revisions ORDER BY id)",
        "SELECT json_group_array(json_array(revision_id,title,body)) FROM (SELECT * FROM a_understanding_revision_content ORDER BY revision_id)",
        "SELECT json_group_array(json_array(understanding_revision_id,ordinal,role,state,source_id,source_revision_id)) FROM (SELECT * FROM a_understanding_revision_sources ORDER BY understanding_revision_id,ordinal)",
        "SELECT json_group_array(json_array(id,moment_id,understanding_id,target_revision_id,created_at)) FROM (SELECT * FROM a_understanding_followup_links ORDER BY id)",
        "SELECT json_group_array(json_array(op_id,kind,state,prepared_at,settled_at,result_kind,result_id,result_revision_id,result_removed)) FROM (SELECT * FROM a_operation_receipts ORDER BY op_id)",
    ] {
        parts.push(sqlx::query_scalar::<_,String>(query).fetch_one(&mut *c).await.map_err(sql_fail)?);
    }
    Ok(sha256_hex(
        &serde_json::to_vec(&parts).map_err(|_| fail("a_manifest_encoding"))?,
    ))
}
async fn read_receipt(c: &mut SqliteConnection, op: &str) -> Result<ReceiptView, MigrationError> {
    let row=sqlx::query("SELECT state,result_kind,result_id,result_revision_id,result_removed FROM a_operation_receipts WHERE op_id=?").bind(op).fetch_optional(&mut *c).await.map_err(sql_fail)?;
    let Some(r) = row else {
        return Ok(ReceiptView {
            op_id: op.into(),
            state: "not_found".into(),
            result_id: None,
            revision: None,
        });
    };
    let state: String = r.get(0);
    let kind: Option<String> = r.get(1);
    let id: Option<String> = r.get(2);
    let revision: Option<String> = r.get(3);
    let removed: i64 = r.get(4);
    let state = match state.as_str() {
        "pending" => "unknown".into(),
        "not_applied" => "not_applied".into(),
        _ if removed == 1 => "committed_result_removed".into(),
        #[cfg(feature="android-v15-full")]
        _ if kind.as_deref()==Some("core_ack")=>"committed_current".into(),
        _ if kind.as_deref() == Some("deletion_ack") => "committed_deleted".into(),
        _ => {
            let query = if kind.as_deref() == Some("source_revision") {
                "SELECT current_revision_id FROM source_heads WHERE id=? AND lifecycle_state='active'"
            } else {
                "SELECT current_revision_id FROM a_understanding_heads WHERE id=?"
            };
            let current: Option<String> = sqlx::query_scalar(query)
                .bind(&id)
                .fetch_optional(&mut *c)
                .await
                .map_err(sql_fail)?;
            if current == revision {
                "committed_current".into()
            } else {
                "committed_superseded".into()
            }
        }
    };
    Ok(ReceiptView {
        op_id: op.into(),
        state,
        result_id: id,
        revision,
    })
}
pub(super) async fn verify_graph(c: &mut SqliteConnection) -> Result<(), MigrationError> {
    let heads: Vec<(String, String, String, String)> = sqlx::query_as(
        "SELECT id,current_revision_id,created_at,last_saved_at FROM a_understanding_heads",
    )
    .fetch_all(&mut *c)
    .await
    .map_err(sql_fail)?;
    for (id, current, created, saved) in heads {
        if !id_ok(&id, "u_") || !time_ok(&created) || !time_ok(&saved) {
            return Err(fail("a_head_shape"));
        }
        let revisions:Vec<(String,i64,Option<String>,String,String)>=sqlx::query_as("SELECT id,seq,predecessor_id,author,created_at FROM a_understanding_revisions WHERE understanding_id=? ORDER BY seq").bind(&id).fetch_all(&mut *c).await.map_err(sql_fail)?;
        let mut previous = None;
        let mut max_time = created.clone();
        for (n, (rid, seq, predecessor, author, at)) in revisions.iter().enumerate() {
            if !id_ok(rid, "ur_")
                || *seq != (n + 1) as i64
                || predecessor != &previous
                || !(author=="user" || (cfg!(feature="android-v15-full") && matches!(author.as_str(),"assisted"|"adopted_ai")))
                || !time_ok(at)
                || (n == 0 && at != &created)
            {
                return Err(fail("a_revision_graph"));
            }
            max_time = max_time.max(at.clone());
            let u = get(c, &id, Some(rid)).await?;
            check_text(&u.title, &u.body)?;
            if u.refs.is_empty() || u.refs.len() > 32 {
                return Err(fail("a_refs_graph"));
            }
            let mut starts = 0;
            let mut sources = BTreeSet::new();
            for (i, r) in u.refs.iter().enumerate() {
                if r.ordinal != (i + 1) as i64 || !matches!(r.role.as_str(), "start" | "later") {
                    return Err(fail("a_refs_graph"));
                }
                if r.role == "start" {
                    starts += 1
                }
                if r.state == "bound" {
                    let source = r.source.as_ref().ok_or_else(|| fail("a_bound_ref"))?;
                    if !sources.insert(source.clone()) {
                        return Err(fail("a_duplicate_source"));
                    }
                    let live:bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM source_heads h JOIN source_revisions r ON r.source_id=h.id JOIN source_revision_content c ON c.revision_id=r.id WHERE h.id=? AND r.id=? AND h.lifecycle_state='active')")
                        .bind(source).bind(&r.revision).fetch_one(&mut *c).await.map_err(sql_fail)?;
                    if !live {
                        return Err(fail("a_bound_ref_not_readable"));
                    }
                } else if r.state != "removed" || r.source.is_some() || r.revision.is_some() {
                    return Err(fail("a_removed_ref"));
                }
            }
            if starts > 1 {
                return Err(fail("a_multiple_start"));
            }
            // Later revisions may omit start; deletion may leave the original
            // start removed. The first revision must still carry its one role.
            if n == 0 && starts != 1 {
                return Err(fail("a_first_revision_start"));
            }
            previous = Some(rid.clone());
        }
        if previous.as_ref() != Some(&current) || saved != max_time {
            return Err(fail("a_head_not_latest"));
        }
    }
    if count(c,"SELECT COUNT(*) FROM a_understanding_followup_links l JOIN source_heads h ON h.id=l.moment_id WHERE h.lifecycle_state!='active' OR h.current_revision_id IS NULL").await?!=0 {return Err(fail("a_deleted_moment_link"))}
    let links: Vec<(String, String)> =
        sqlx::query_as("SELECT id,created_at FROM a_understanding_followup_links")
            .fetch_all(&mut *c)
            .await
            .map_err(sql_fail)?;
    if links
        .iter()
        .any(|(id, at)| !id_ok(id, "uf_") || !time_ok(at))
    {
        return Err(fail("a_link_shape"));
    }
    if count(c, "SELECT COUNT(*) FROM a_operation_receipts").await? > 64
        || count(
            c,
            "SELECT COUNT(*) FROM a_operation_receipts WHERE state='pending'",
        )
        .await?
            > 1
    {
        return Err(fail("a_receipt_limits"));
    }
    let receipts=sqlx::query("SELECT op_id,prepared_at,settled_at,result_kind,result_id,result_revision_id,kind,state,result_removed FROM a_operation_receipts").fetch_all(&mut *c).await.map_err(sql_fail)?;
    for r in receipts {
        let id: String = r.get(0);
        let prepared: String = r.get(1);
        let settled: Option<String> = r.get(2);
        let kind: Option<String> = r.get(3);
        if !id_ok(&id, "ua_")
            || !time_ok(&prepared)
            || settled.as_ref().is_some_and(|s| !time_ok(s))
        {
            return Err(fail("a_receipt_shape"));
        }
        let result: Option<String> = r.get(4);
        let revision: Option<String> = r.get(5);
        let operation: String = r.get(6);
        let state: String = r.get(7);
        let removed: i64 = r.get(8);
        let no_result = kind.is_none() && result.is_none() && revision.is_none();
        let deleting = matches!(operation.as_str(), "u_delete" | "moment_delete");
        let shape = match state.as_str() {
            "pending" => settled.is_none() && no_result && removed == 0,
            "not_applied" => settled.is_some() && no_result && removed == 0,
            "committed" => {
                settled.is_some()
                    && match removed {
                        1 => no_result && !deleting,
                        0 => match kind.as_deref() {
                            #[cfg(feature="android-v15-full")]
                            Some("core_ack")=>result.is_none() && revision.is_none() && matches!(operation.as_str(),
                                "set_preferences"|"set_moment_flags"|"set_view_flags"|"record_save"|"record_correct"|"record_delete"|"record_skip"|"record_reject"|"revision_purge"|"set_filter_terms"|"ai_consume"|"ai_settle"|"ai_cleanup"|"p4_consume"|"p4_settle"|"p4_accept"|"p4_revise"|"p4_remove"|"p4_purge"|"p4_cleanup"),
                            Some("deletion_ack") => {
                                deleting && result.is_none() && revision.is_none()
                            }
                            Some("understanding_revision") => {
                                matches!(operation.as_str(), "u_create" | "u_revise")
                                    && result.is_some()
                                    && revision.is_some()
                            }
                            Some("source_revision") => {
                                matches!(
                                    operation.as_str(),
                                    "moment_create" | "moment_create_linked" | "moment_correct"
                                ) && result.is_some()
                                    && revision.is_some()
                            }
                            _ => false,
                        },
                        _ => false,
                    }
            }
            _ => false,
        };
        if !shape {
            return Err(fail("a_receipt_shape"));
        }
        let query=match kind.as_deref(){Some("source_revision")=>Some("SELECT EXISTS(SELECT 1 FROM source_revisions r JOIN source_heads h ON h.id=r.source_id JOIN source_revision_content c ON c.revision_id=r.id WHERE r.source_id=? AND r.id=? AND h.lifecycle_state='active')"),Some("understanding_revision")=>Some("SELECT EXISTS(SELECT 1 FROM a_understanding_revisions WHERE understanding_id=? AND id=?)"),_=>None};
        if let Some(query) = query {
            let found: bool = sqlx::query_scalar(query)
                .bind(result)
                .bind(revision)
                .fetch_one(&mut *c)
                .await
                .map_err(sql_fail)?;
            if !found {
                return Err(fail("a_receipt_result_missing"));
            }
        }
    }
    Ok(())
}
