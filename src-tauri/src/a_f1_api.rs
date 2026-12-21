//! Typed, fixed A application adapter. No path, SQL, clock, recovery policy or
//! fault input; RAM tokens never enter receipts and op_id is read-only.
use super::transactions::*;
use super::*;
use std::collections::HashMap;
use tokio::sync::Mutex;

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum SourceInput {
    Add { source: String, revision: String, role: String },
    Keep { ordinal: i64 },
}
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "kind", deny_unknown_fields)]
pub(crate) enum Input {
    #[serde(rename = "moment_create")]
    Moment { content: String },
    #[serde(rename = "moment_correct")]
    CorrectMoment { id: String, expected: String, content: String },
    #[serde(rename = "moment_delete")]
    DeleteMoment { id: String, expected: String },
    #[serde(rename = "u_create")]
    Create { title: Option<String>, body: String, sources: Vec<SourceInput> },
    #[serde(rename = "u_revise")]
    Revise { id: String, expected: String, title: Option<String>, body: String, sources: Vec<SourceInput> },
    #[serde(rename = "u_delete")]
    DeleteUnderstanding { id: String, expected: String },
    #[serde(rename = "moment_create_linked")]
    LinkedMoment { content: String, understanding: String, expected: String },
}
impl Input {
    fn request(self) -> Request {
        let choices = |sources: Vec<SourceInput>| sources.into_iter().map(|s| match s {
            SourceInput::Add { source, revision, role } => SourceChoice::Add { source, revision, role },
            SourceInput::Keep { ordinal } => SourceChoice::Keep(ordinal),
        }).collect();
        match self {
            Self::Moment { content } => Request::Moment { content },
            Self::CorrectMoment { id, expected, content } => Request::CorrectMoment { id, expected, content },
            Self::DeleteMoment { id, expected } => Request::DeleteMoment { id, expected },
            Self::Create { title, body, sources } => Request::Create { title, body, sources: choices(sources) },
            Self::Revise { id, expected, title, body, sources } => Request::Revise { id, expected, title, body, sources: choices(sources) },
            Self::DeleteUnderstanding { id, expected } => Request::DeleteUnderstanding { id, expected },
            Self::LinkedMoment { content, understanding, expected } => Request::LinkedMoment { content, understanding, expected },
        }
    }
}
fn receipt(r: ReceiptView) -> Value {
    json!({"op_id":r.op_id,"state":r.state,"result_id":r.result_id,"revision":r.revision})
}
pub(super) fn clock() -> Result<String, MigrationError> {
    let format = time::format_description::parse_borrowed::<2>("[year]-[month]-[day]T[hour]:[minute]:[second].[subsecond digits:3]Z")
        .map_err(|_| fail("a_clock"))?;
    time::OffsetDateTime::now_utc().format(&format).map_err(|_| fail("a_clock"))
}
pub(super) struct Api {
    owner: Arc<Owner>,
    handles: Mutex<HashMap<String, Handle>>,
    cursors: Mutex<HashMap<String, Cursor>>,
}
impl Api {
    pub(super) fn new(owner: Owner) -> Self {
        Self { owner: Arc::new(owner), handles: Mutex::new(HashMap::new()), cursors: Mutex::new(HashMap::new()) }
    }
    pub(super) async fn ready(&self) -> Result<Value, MigrationError> {
        let c = self.owner.read_connection().await?; c.close().await.map_err(sql_fail)?;
        Ok(json!({"state":"ready","contract_id":CONTRACT,"schema_version":15001,"application_id":APP,"synthetic_only":true,"capability":"v15-understanding-a"}))
    }
    pub(super) async fn begin(&self, input: Input) -> Result<Value, MigrationError> {
        let (h, impact) = self.owner.begin_with_impact(&input.request()).await?;
        let token = random_id("edit_")?;
        self.handles.lock().await.insert(token.clone(), h);
        Ok(json!({"handle":token,"impact":impact}))
    }
    pub(super) async fn abandon(&self, token: &str) -> Result<(), MigrationError> {
        let h = self.handles.lock().await.get(token).cloned().ok_or_else(|| fail("a_invalid_handle"))?;
        self.owner.abandon(&h).await?;
        self.handles.lock().await.remove(token);
        Ok(())
    }
    pub(super) async fn submit(&self, token: &str, input: Input) -> Result<Value, MigrationError> {
        let h = self.handles.lock().await.get(token).cloned().ok_or_else(|| fail("a_invalid_handle"))?;
        Ok(receipt(self.owner.submit(&h, input.request(), &clock()?, Fault::None).await?))
    }
    pub(super) async fn status(&self, op: &str) -> Result<Value, MigrationError> {
        Ok(receipt(self.owner.status(op).await?))
    }
    pub(super) async fn operations(&self) -> Result<Value, MigrationError> {
        let rows = self.owner.operations().await?;
        Ok(Value::Array(rows.into_iter().map(|r| json!({"view":receipt(r.view),"kind":r.kind,"prepared_at":r.prepared_at,"settled_at":r.settled_at})).collect()))
    }
    pub(super) async fn resolve(&self, op: &str) -> Result<Value, MigrationError> {
        self.owner.resolve_pending(op, &clock()?).await?;
        self.status(op).await
    }
    pub(super) async fn acknowledge(&self, op: &str, confirmed: bool) -> Result<Value, MigrationError> {
        self.owner.acknowledge(op, confirmed).await?;
        Ok(json!({"closure":"closed"}))
    }
    pub(super) async fn understanding(&self, id: &str, revision: Option<&str>) -> Result<Value, MigrationError> {
        let u = self.owner.get(id, revision).await?;
        let refs: Vec<_> = u.refs.into_iter().map(|r| json!({"ordinal":r.ordinal,"role":r.role,"state":r.state,"source":r.source,"revision":r.revision})).collect();
        Ok(json!({"id":u.id,"revision":u.revision,"seq":u.seq,
            "created_at":u.created_at, "saved_at":u.saved_at, "predecessor":u.predecessor,
            "title":u.title,"body":u.body,"refs":refs}))
    }
    pub(super) async fn understandings(&self, limit: usize, token: Option<&str>) -> Result<Value, MigrationError> {
        let cursor = match token {
            None => None,
            Some(t) => Some(self.cursors.lock().await.get(t).cloned().ok_or_else(|| fail("a_cursor_or_limit"))?),
        };
        let (ids, next) = self.owner.list(limit, cursor.as_ref()).await?;
        let next = match next {
            Some(c) => { let t = random_id("page_")?; self.cursors.lock().await.insert(t.clone(), c); Some(t) },
            None => None,
        };
        Ok(json!({"ids":ids,"cursor":next}))
    }
    pub(super) async fn by_moment(&self, id: &str) -> Result<Value, MigrationError> {
        Ok(json!(self.owner.by_moment(id).await?))
    }
    pub(super) async fn moments(&self, limit: usize, before: Option<&str>) -> Result<Value, MigrationError> {
        if !(1..=50).contains(&limit) { return Err(fail("a_cursor_or_limit")); }
        // Opaque RAM cursor binds the active profile, range and deterministic order.
        let cursor = match before {
            None => None,
            Some(t) => Some(self.cursors.lock().await.get(t).cloned().ok_or_else(|| fail("a_cursor_or_limit"))?),
        };
        if cursor.as_ref().is_some_and(|c| c.profile != self.owner.profile.receipt.profile_id || c.scope != "all-moments") {
            return Err(fail("a_cursor_or_limit"));
        }
        let (time,id) = cursor.as_ref().map(|c| (c.saved.as_str(),c.id.as_str())).unwrap_or(("9999","~"));
        let mut c = self.owner.read_connection().await?;
        let rows = sqlx::query("SELECT e.id,h.current_revision_id,e.content,e.created_at,e.updated_at,l.understanding_id,l.target_revision_id FROM experience_entries e JOIN source_heads h ON h.id=e.id LEFT JOIN a_understanding_followup_links l ON l.moment_id=e.id WHERE h.lifecycle_state='active' AND (e.created_at<? OR (e.created_at=? AND e.id<?)) ORDER BY e.created_at DESC,e.id DESC LIMIT ?")
            .bind(time).bind(time).bind(id).bind(limit as i64).fetch_all(&mut *c).await.map_err(sql_fail)?;
        c.close().await.map_err(sql_fail)?;
        let items: Vec<_> = rows.iter().map(|r| json!({"id":r.get::<String,_>(0),"revision":r.get::<String,_>(1),"content":r.get::<String,_>(2),"created_at":r.get::<String,_>(3),"updated_at":r.get::<String,_>(4),
            "links":r.get::<Option<String>,_>(5).map(|id|
                vec![json!({"understanding":id, "revision":r.get::<String,_>(6)})]
            ).unwrap_or_default()})).collect();
        let next = if let Some(row)=rows.last() {
            let t=random_id("page_")?;
            self.cursors.lock().await.insert(t.clone(),Cursor { profile:self.owner.profile.receipt.profile_id.clone(), scope:"all-moments".into(), saved:row.get(3),id:row.get(0) });
            Some(t)
        } else { None };
        Ok(json!({"items":items,"cursor":next}))
    }
    pub(super) async fn moment(&self, id: &str, revision: Option<&str>) -> Result<Value, MigrationError> {
        let mut c=self.owner.read_connection().await?;
        let row=sqlx::query("SELECT r.id,c.content,h.created_at,h.updated_at,h.current_revision_id FROM source_heads h JOIN source_revisions r ON r.source_id=h.id JOIN source_revision_content c ON c.revision_id=r.id WHERE h.id=? AND h.lifecycle_state='active' AND r.id=COALESCE(?,h.current_revision_id)")
            .bind(id).bind(revision).fetch_optional(&mut *c).await.map_err(sql_fail)?.ok_or_else(|| fail("a_source_not_found"))?;
        let links=sqlx::query("SELECT understanding_id,target_revision_id FROM a_understanding_followup_links WHERE moment_id=?").bind(id).fetch_all(&mut *c).await.map_err(sql_fail)?;
        let links:Vec<_>=links.into_iter().map(|r|json!({"understanding":r.get::<String,_>(0),"revision":r.get::<String,_>(1)})).collect();
        let result=json!({"id":id,"revision":row.get::<String,_>(0),"content":row.get::<String,_>(1),"created_at":row.get::<String,_>(2),"updated_at":row.get::<String,_>(3),"current_revision":row.get::<String,_>(4),"links":links});
        c.close().await.map_err(sql_fail)?;
        Ok(result)
    }
}

#[cfg(test)]
impl Api {
    pub(super) async fn export_fixture(&self) -> Result<Value,MigrationError> {
        portability::bundle(&self.owner,&clock()?).await
    }
}
