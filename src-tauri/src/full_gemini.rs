//! Decode only a single final text part. Each caller still validates its own
//! exact JSON schema, sources and quotations before using that text.
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Envelope {
    model_version: String,
    #[serde(default, rename = "modelStatus")]
    _model_status: ModelStatus,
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
    #[serde(default)]
    role: Role,
    parts: Vec<Part>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Part {
    text: String,
    // Optional opaque provider data. Never include it in review or persistence.
    #[serde(
        rename = "thoughtSignature",
        default,
        deserialize_with = "discard_signature"
    )]
    _signature: (),
}

fn discard_signature<'de, D: serde::Deserializer<'de>>(d: D) -> Result<(), D::Error> {
    let value = String::deserialize(d)?;
    if value.is_empty()
        || !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"+/-_=".contains(&b))
    {
        return Err(serde::de::Error::custom("invalid signature field"));
    }
    Ok(())
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Role {
    #[default]
    #[serde(skip)]
    Missing,
    Model,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ModelStatus {
    #[serde(rename = "modelStage")]
    _model_stage: Stage,
    #[serde(rename = "message")]
    _message: Option<String>,
    #[serde(rename = "retirementTime")]
    _retirement_time: Option<String>,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
enum Stage {
    #[default]
    #[serde(skip)]
    Unspecified,
    Stable,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Purpose {
    Single,
    Comparison,
}

pub(super) fn text(bytes: &[u8], model: &str, purpose: Purpose) -> Option<String> {
    let e: Envelope = serde_json::from_slice(bytes).ok()?;
    if e.model_version != model
        || e.candidates.len() != 1
        || e.prompt_feedback
            .is_some_and(|f| f.block_reason.is_some() || f.safety_ratings.iter().any(|r| r.blocked))
        || e.usage_metadata.is_some_and(|u| u.candidates_token_count
            .checked_add(u.thoughts_token_count)
            .and_then(|out| out.checked_add(u.prompt_token_count)).is_none())
    {
        return None;
    }
    let c = e.candidates.into_iter().next()?;
    if c.finish_reason != "STOP"
        || c.index != 0
        || c.safety_ratings.iter().any(|r| r.blocked)
        || (purpose == Purpose::Comparison && matches!(c.content.role, Role::Missing))
        || c.content.parts.len() != 1
    {
        return None;
    }
    let part = c.content.parts.into_iter().next()?;
    if part.text.trim().is_empty() {
        return None;
    }
    Some(part.text)
}

// After strict decoding failed, classify only service control fields. No raw
// response, message or arbitrary provider string is passed back to the UI.
pub(super) fn rejection(bytes: &[u8]) -> &'static str {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Status {
        #[serde(default)]
        candidates: Vec<Finish>,
        prompt_feedback: Option<Feedback>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Finish {
        finish_reason: Option<String>,
        #[serde(default)]
        safety_ratings: Vec<Rating>,
    }
    if let Ok(status) = serde_json::from_slice::<Status>(bytes) {
        if status.prompt_feedback.is_some_and(|f| {
            f.block_reason.is_some() || f.safety_ratings.iter().any(|r| r.blocked)
        }) {
            return "core_dialogue_blocked";
        }
        if let [candidate] = status.candidates.as_slice() {
            match candidate.finish_reason.as_deref() {
                Some("MAX_TOKENS") => return "core_output_capacity",
                Some("SAFETY" | "BLOCKLIST" | "PROHIBITED_CONTENT" | "SPII" | "RECITATION") => {
                    return "core_dialogue_blocked";
                }
                _ if candidate.safety_ratings.iter().any(|r| r.blocked) => {
                    return "core_dialogue_blocked";
                }
                _ => {}
            }
        }
    }
    "core_dialogue_envelope"
}
