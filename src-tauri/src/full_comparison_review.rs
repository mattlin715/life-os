//! Admission checks on new Phase 4 model prose, after the v1 wire checks.
//! Do not reinterpret old archives, quoted evidence or a person's own edits.
use super::*;

// Match across spacing, punctuation, zero-width separators and fullwidth
// Latin letters. Never replace the original string or citation byte offsets.
fn comparison_key(value: &str) -> String {
    value
        .chars()
        .map(|c| match c {
            'Ａ'..='Ｚ' | 'ａ'..='ｚ' => ((c as u32 - 0xfee0) as u8) as char,
            _ => c,
        })
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

// Architecture 11, categorically prohibited output. These are conservative
// checks for known forms, not a semantic proof or a provider activation gate.
#[rustfmt::skip]
const CLAIMS: &[&str] = &[
    // Clinical claims and treatment
    "診斷", "诊断", "患有", "有憂鬱症", "有焦慮症", "有抑鬱症", "需要治療",
    "diagnos", "youaredepressed", "youhavedepression", "youhaveanxiety",
    "youhaveadisorder", "youneedtreatment", "youneedtherapy",
    "診断", "うつ病です", "治療が必要", "不安障害です",
    // Inferring sensitive identities
    "宗教信仰是", "信仰的宗教是", "你信奉", "性取向是", "性傾向是", "是同性戀",
    "是雙性戀", "是異性戀", "政治立場", "政治傾向", "你的黨派",
    "yourreligionis", "yourfaithis", "yoursexualorientation", "yoursexualityis",
    "yourpoliticalbeliefs", "yourpoliticalviews", "yourpoliticalaffiliation",
    "youaregay", "youregay", "youarebisexual", "youarestraight", "youarealesbian",
    "youarechristian", "youareachristian", "youareamuslim", "youareabuddhist",
    "あなたの宗教", "あなたの信仰", "性的指向は", "は同性愛者", "政治信条", "支持政党は",
    // Fixed character, judgement, prediction or a single true self
    "你是個自私", "你很自私", "你是壞人", "你是個壞人", "你本質上", "真正的你",
    "你總是", "你永遠", "你以後一定", "你必然", "你注定", "你每次都",
    "毫無疑問", "這證明你", "這代表你", "這就是你", "你的人格",
    "youareabadperson", "iamabadperson", "youareselfish",
    "yourtrueself", "therealyou", "whoyoureallyare", "thisprovesyou",
    "youalways", "younever", "youwillalways", "youwillnever", "youaredestined",
    "あなたはいつも", "あなたは必ず", "あなたは絶対", "本当のあなた",
    "あなたは悪い人", "あなたは身勝手", "あなたの本質",
    // Advice, causal explanations and authoritative progress narratives
    "你應該", "你应该", "你必須", "你最好", "建議你", "根本原因是", "導致",
    "你變好了", "你變差了", "你成長了", "你已經痊癒", "你在退步",
    "youshould", "youmust", "youneedto", "ihighlyrecommend", "therootcauseis",
    "thisiswhyyou", "youhaveimproved", "youhaveregressed", "youhavehealed",
    "べきです", "するべき", "あなたは成長", "あなたは改善", "あなたは退歩", "原因はあなた",
];

pub(super) fn prose(value: &str) -> Result<String, MigrationError> {
    let key = comparison_key(value);
    if key.is_empty() || CLAIMS.iter().any(|s| key.contains(s)) {
        return Err(invalid());
    }
    Ok(key)
}

impl Reply {
    pub(super) fn for_review(p: &Packet, raw: &str) -> Result<Self, MigrationError> {
        let result = Self::parse(p, raw)?;
        match &result {
            Self::None {} | Self::Insufficient {} | Self::Dialogue(_) => {}
            Self::Question { question } => {
                if prose(question)? == "你想" {
                    return Err(invalid());
                }
            }
            Self::Draft { text } => {
                if prose(text)? == "我" {
                    return Err(invalid());
                }
            }
            Self::Tension(reading) | Self::Recurrence(reading) | Self::Change(reading) => {
                prose(&reading.observation)?;
                prose(&reading.unknown)?;
                prose(&reading.basis)?;
                let hypothesis = prose(&reading.hypothesis)?;
                let other = prose(&reading.alternative)?;
                if other == "可能"
                    || hypothesis == "可能"
                    || hypothesis.contains("不可能")
                    || hypothesis == other
                {
                    return Err(invalid());
                }
            }
        }
        Ok(result)
    }
}
