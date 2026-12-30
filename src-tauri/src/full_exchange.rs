//! Single-use handoff from a disclosed packet to the approved transport.
//! The renderer never supplies a URL, epoch, model, bytes, or a reply.
use super::*;

fn decode(bytes: &[u8]) -> Result<String, MigrationError> {
    gemini::text(bytes, MODEL, gemini::Purpose::Comparison).ok_or_else(invalid)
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
        if status == Some("invalid") && !error.code.starts_with("core_dialogue_") {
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
            if wire != p.wire()? || current_epoch()? != epoch || !t.current(token, epoch) {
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
                    "core_access_refused" | "core_quota" | "core_service_unavailable"
                    | "core_provider_capacity" | "core_provider_request" | "core_output_capacity" => {
                        Some("failed")
                    }
                    _ => None,
                };
                return Err(self.stop_exchange(owner, p, e, status).await);
            }
        };
        let raw = match decode(&bytes) {
            Ok(v) => v,
            Err(_) if p.dialogue.is_some() => {
                let code = gemini::rejection(&bytes);
                let status = if code == "core_output_capacity" { "failed" } else { "invalid" };
                return Err(self.stop_exchange(owner, p, fail(code), Some(status)).await);
            }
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
        let dialogue = p.dialogue.is_some();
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
            result.map_err(|e| {
                if !dialogue {
                    fail("core_comparison_reply_invalid")
                } else if e.code.starts_with("core_dialogue_") {
                    e
                } else {
                    fail("core_dialogue_format")
                }
            })?
        ))
    }
}

#[cfg(all(test, not(target_os = "android")))]
#[test]
fn gemini_metadata_exchange() {
    let v = json!({"modelVersion":MODEL,"modelStatus":{"modelStage":"STABLE","message":"metadata"},
        "candidates":[{"finishReason":"STOP","content":{"role":"model",
        "parts":[{"text":"{}","thoughtSignature":"YWJjZA=="}]}}]});
    let read = |value: &Value| decode(value.to_string().as_bytes());
    assert_eq!(read(&v).unwrap(), "{}");
    for (path, field) in [
        ("/modelStatus", json!({"modelStage":"PREVIEW"})),
        ("/modelStatus", json!(null)),
        (
            "/candidates/0/content/parts/0/thoughtSignature",
            json!(null),
        ),
        ("/candidates/0/content/parts/0/thoughtSignature", json!({})),
        ("/candidates/0/content/parts/0/thoughtSignature", json!("")),
        (
            "/candidates/0/content/parts/0",
            json!({"text":"{}", "thought":true}),
        ),
        (
            "/candidates/0/content/parts/0",
            json!({"text":"{}", "functionCall":{}}),
        ),
        ("/candidates/0/content/role", json!("user")),
    ] {
        let mut bad = v.clone();
        *bad.pointer_mut(path).unwrap() = field;
        assert!(read(&bad).is_err(), "{path}");
    }
    let mut blocked = v.clone();
    blocked["candidates"][0]["safetyRatings"] = json!([{"blocked":true}]);
    assert!(read(&blocked).is_err());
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
            "/candidates/0/content/parts/0",
            json!({"text":"a","functionCall":{}}),
        ),
        ("/candidates/0/index", json!(1)),
        ("/candidates/0/safetyRatings/0/blocked", json!(true)),
        ("/usageMetadata",json!({"promptTokenCount":u64::MAX,"candidatesTokenCount":2})),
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
    decode(&bytes).unwrap();
    let mut large = valid;
    large["usageMetadata"]=json!({"promptTokenCount":48000,"candidatesTokenCount":5500});
    large["candidates"][0]["content"]["parts"][0]["text"]=json!("日".repeat(24000));
    assert_eq!(check(&large).unwrap().len(),72000);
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
