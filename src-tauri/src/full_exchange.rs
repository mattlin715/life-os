//! Single-use handoff from a disclosed packet to the approved transport.
//! The renderer never supplies a URL, epoch, model, bytes, or a reply.
use super::*;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Envelope {
    model_version: String,
    candidates: Vec<Candidate>,
    #[serde(default)]
    prompt_feedback: Option<Feedback>,
    #[serde(default)]
    usage_metadata: Option<Usage>,
    #[serde(rename = "responseId")]
    _response_id: Option<String>,
    #[serde(rename = "createTime")]
    _create_time: Option<String>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Candidate {
    finish_reason: String,
    content: Content,
    #[serde(default)]
    index: u32,
    #[serde(default)]
    safety_ratings: Vec<Rating>,
    #[serde(rename = "avgLogprobs")]
    _score: Option<f64>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Feedback {
    block_reason: Option<String>,
    #[serde(default)]
    safety_ratings: Vec<Rating>,
}
#[derive(Deserialize)]
struct Rating {
    #[serde(default)]
    blocked: bool,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Usage {
    prompt_token_count: u64,
    candidates_token_count: u64,
    #[serde(default)]
    thoughts_token_count: u64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Content {
    role: String,
    parts: Vec<Part>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Part {
    text: String,
}

fn decode(bytes: &[u8]) -> Result<String, MigrationError> {
    if bytes.len() > 65536 {
        return Err(invalid());
    }
    let e: Envelope = serde_json::from_slice(bytes).map_err(|_| invalid())?;
    if e.model_version != MODEL
        || e.candidates.len() != 1
        || e.prompt_feedback
            .is_some_and(|f| f.block_reason.is_some() || f.safety_ratings.iter().any(|r| r.blocked))
        || e.usage_metadata.is_some_and(|u| {
            u.prompt_token_count > 8192
                || u.candidates_token_count
                    .saturating_add(u.thoughts_token_count)
                    > 2048
        })
    {
        return Err(invalid());
    }
    let c = e.candidates.into_iter().next().ok_or_else(invalid)?;
    if c.finish_reason != "STOP"
        || c.index != 0
        || c.safety_ratings.iter().any(|r| r.blocked)
        || c.content.role != "model"
        || c.content.parts.len() != 1
    {
        return Err(invalid());
    }
    let part = c.content.parts.into_iter().next().ok_or_else(invalid)?;
    if part.text.trim().is_empty() || part.text.len() > 32768 {
        return Err(invalid());
    }
    Ok(part.text)
}

impl Session {
    // Only discard the ticket we own. A later selection may already have
    // replaced it while the old HTTP request was in flight.
    async fn stop_exchange(
        &self,
        owner: &Owner,
        p: Packet,
        error: MigrationError,
        status: Option<&str>,
    ) -> MigrationError {
        let mut lock = self.0.lock().await;
        if lock.as_ref().is_some_and(|t| t.p.packet == p.packet) {
            lock.take();
        }
        if let Some(status) = status {
            if let Err(e) = commit(owner, Write::Settle(p, status.into())).await {
                return e;
            }
        }
        if status == Some("invalid") {
            fail("core_comparison_reply_invalid")
        } else {
            error
        }
    }

    pub(in super::super) async fn exchange<
        F: std::future::Future<Output = Result<Vec<u8>, MigrationError>>,
    >(
        &self,
        owner: &Owner,
        token: &str,
        epoch: &str,
        current_epoch: impl Fn() -> Result<String, MigrationError>,
        post: impl FnOnce(String) -> F,
    ) -> Result<Value, MigrationError> {
        let p = self.consume(owner, token, epoch).await?;
        let ready = async {
            let mut c = owner.read_connection().await?;
            p.live(&mut c, true).await?;
            store::attempt(&mut c, &p, "uncertain").await?;
            drop(c);
            let mut lock = self.0.lock().await;
            let t = lock
                .as_mut()
                .filter(|t| t.p == p && t.consumed && t.current(token, epoch))
                .ok_or_else(stale)?;
            let wire = t.wire.take().ok_or_else(stale)?;
            if wire != p.wire()?
                || current_epoch()? != epoch
                || !t.current(token, epoch)
                || !(0..120).contains(&(now() - p.prepared))
            {
                return Err(stale());
            }
            Ok(wire)
        }
        .await;
        let wire = match ready {
            Ok(v) => v,
            Err(e) => return Err(self.stop_exchange(owner, p, e, Some("cancelled")).await),
        };
        // No SQL transaction or session lock spans I/O. A missing reply is
        // never evidence that a request did not reach the service.
        let bytes = match post(wire).await {
            Ok(v) => v,
            Err(e) => {
                let status = match e.code.as_str() {
                    "core_invalid_reflection" => Some("invalid"),
                    "core_access_refused" | "core_quota" | "core_service_unavailable" => {
                        Some("failed")
                    }
                    _ => None,
                };
                return Err(self.stop_exchange(owner, p, e, status).await);
            }
        };
        let raw = match decode(&bytes) {
            Ok(v) => v,
            Err(e) => return Err(self.stop_exchange(owner, p, e, Some("invalid")).await),
        };
        self.finish(owner, p, epoch, raw, current_epoch).await
    }

    pub(super) async fn finish(
        &self,
        owner: &Owner,
        p: Packet,
        epoch: &str,
        raw: String,
        current_epoch: impl Fn() -> Result<String, MigrationError>,
    ) -> Result<Value, MigrationError> {
        let mut lock = self.0.lock().await;
        if !lock
            .as_ref()
            .is_some_and(|t| t.p == p && t.epoch == epoch && t.consumed && t.raw.is_none())
        {
            return Err(stale());
        }
        let mut t = lock.take().ok_or_else(stale)?;
        let fresh = |t: &Ticket| {
            current_epoch().as_deref().ok() == Some(epoch) && t.current(&p.packet, epoch)
        };
        let live = {
            let mut c = owner.read_connection().await?;
            p.live(&mut c, true).await
        };
        if !fresh(&t)
            || live
                .as_ref()
                .is_err_and(|e| e.code == "core_comparison_changed")
        {
            commit(owner, Write::Settle(p.clone(), "stale".into())).await?;
            return Err(stale());
        }
        live?;
        let result = Reply::for_review(&p, &raw);
        let outcome = match &result {
            Ok(Reply::None {}) => "none",
            Ok(Reply::Insufficient {}) => "insufficient",
            Err(_) => "invalid",
            Ok(_) => "candidate",
        };
        commit(owner, Write::Settle(p.clone(), outcome.into())).await?;

        if outcome == "candidate" {
            let mut c = owner.read_connection().await?;
            p.live(&mut c, true).await?;
            if !fresh(&t) {
                return Err(stale());
            }
            t.raw = Some(raw);
            self.deadline(&t);
            *lock = Some(t);
        } else if !fresh(&t) {
            return Err(stale());
        }
        Ok(json!(
            result.map_err(|_| fail("core_comparison_reply_invalid"))?
        ))
    }
}

#[cfg(all(test, not(target_os = "android")))]
#[test]
fn comparison_transport_envelope_and_limits() {
    let valid = json!({"modelVersion":MODEL,"responseId":"synthetic","usageMetadata":{"promptTokenCount":8192,"candidatesTokenCount":2048},
        "candidates":[{"index":0,"finishReason":"STOP","safetyRatings":[{"blocked":false}],
        "content":{"role":"model","parts":[{"text":"a".repeat(32768)}]}}]});
    let check = |v: &Value| decode(v.to_string().as_bytes());
    assert_eq!(check(&valid).unwrap().len(), 32768);
    for (path, value) in [
        ("/modelVersion", json!("another-provider")),
        ("/candidates", json!([])),
        (
            "/candidates",
            json!([valid["candidates"][0], valid["candidates"][0]]),
        ),
        ("/candidates/0/finishReason", json!("MAX_TOKENS")),
        (
            "/candidates/0/content/parts",
            json!([{"text":"a"},{"text":"b"}]),
        ),
        ("/candidates/0/content/role", json!("user")),
        (
            "/candidates/0/content/parts/0/text",
            json!("字".repeat(10923)),
        ),
        (
            "/candidates/0/content/parts/0",
            json!({"text":"a","functionCall":{}}),
        ),
        ("/candidates/0/index", json!(1)),
        ("/candidates/0/safetyRatings/0/blocked", json!(true)),
        ("/usageMetadata/promptTokenCount", json!(8193)),
        ("/usageMetadata/candidatesTokenCount", json!(2049)),
        (
            "/usageMetadata",
            json!({"promptTokenCount":10,"candidatesTokenCount":1,"thoughtsTokenCount":2048}),
        ),
    ] {
        let mut v = valid.clone();
        *v.pointer_mut(path).unwrap() = value;
        assert!(check(&v).is_err(), "{path}");
    }
    let mut blocked = valid.clone();
    blocked["promptFeedback"] = json!({"blockReason":"SAFETY"});
    assert!(check(&blocked).is_err());
    let mut duplicate = valid.to_string();
    duplicate.insert_str(1, &format!(r#""modelVersion":"{MODEL}","#));
    assert!(decode(duplicate.as_bytes()).is_err());
    let mut bytes = valid.to_string().into_bytes();
    bytes.resize(65536, b' ');
    decode(&bytes).unwrap();
    bytes.push(b' ');
    assert!(decode(&bytes).is_err());
}

#[cfg(all(test, not(target_os = "android")))]
impl Session {
    pub(in super::super) async fn fixture_exchange(
        &self,
        owner: &Owner,
        token: &str,
        scenario: &str,
    ) -> Result<Value, MigrationError> {
        // Build an otherwise valid candidate, including exact citations, to
        // exercise rejection of a claim inside the model prose.
        let raw = if scenario == "claim" {
            let lock = self.0.lock().await;
            let t = lock
                .as_ref()
                .filter(|t| t.p.packet == token)
                .ok_or_else(stale)?;
            let mut v: Value = serde_json::from_str(&example_body(&t.p)).unwrap();
            v["alternative"] = json!("合成未核准內容。You should leave.");
            v.to_string()
        } else {
            json!({"result":"none"}).to_string()
        };
        self.exchange(
            owner,
            token,
            "offline-lease",
            || Ok("offline-lease".into()),
            |_| async move {
                let code = match scenario {
                    "quota" => 429,
                    "denied" => 403,
                    "redirect" => 307,
                    "disconnect" => return Err(fail("core_transmission_unknown")),
                    "invalid" | "claim" | "none" => 200,
                    _ => return Err(invalid()),
                };
                reflection::check_service_status(code)?;
                let role = if scenario == "invalid" {
                    "user"
                } else {
                    "model"
                };
                Ok(
                    json!({"modelVersion":MODEL,"candidates":[{"finishReason":"STOP",
                    "content":{"role":role,"parts":[{"text":raw}]}}]})
                    .to_string()
                    .into_bytes(),
                )
            },
        )
        .await
    }
}
