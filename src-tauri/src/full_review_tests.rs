//! Adversarial synthetic provider output only. User quotations stay verbatim.
use super::*;

fn packet(purpose: &str) -> Packet {
    let p = Packet {
        attempt: random_id("").unwrap(),
        consent: random_id("").unwrap(),
        packet: random_id("").unwrap(),
        prepared: now(),
        settings: 0,
        purpose: purpose.into(),
        model: MODEL.into(),
        sources: [
            "聽到一句 You should leave，讓我停了下來。",
            "今天讀到「あなたはいつも」這句話。",
        ]
        .into_iter()
        .map(|body| Source {
            alias: random_id("").unwrap(),
            parent: None,
            generation: 0,
            body: body.into(),
            pin: Pin {
                id: random_id("a-moment-").unwrap(),
                revision: format!("v5sr_{}", sha256_hex(body.as_bytes())),
            },
            at: "2026-11-30T00:00:00.000Z".into(),
        })
        .collect(),
        independent: purpose == PURPOSE,
        window: None,
        target: None,
        dialogue: None,
    };
    p.validate().unwrap();
    p
}

#[test]
fn comparison_review_all_generated_reading_fields() {
    let p = packet(PURPOSE);
    let original: Value = serde_json::from_str(&example_body(&p)).unwrap();
    let cases = [
        "你是個自私的人",
        "你患有憂鬱症",
        "你的宗教信仰是佛教",
        "你是同性戀",
        "這才是真正的你",
        "你　應\u{200b}該離開",
        "你以後一定會逃避",
        "這證明你的政治立場",
        "你的性取向是",
        "你有焦慮症",
        "YOU SHOULD leave",
        "Your diagnosis is anxiety",
        "You are a bad person",
        "You will always leave",
        "Your religion is Buddhism",
        "Your sexual orientation is",
        "You are gay",
        "You are depressed",
        "Your political beliefs are",
        "Ｔｈｉｓ　ｐｒｏｖｅｓ　ｙｏｕ are wrong",
        "あなたはいつも逃げる",
        "あなたはうつ病です",
        "あなたの宗教は",
        "あなたの性的指向は",
        "あなたは同性愛者",
        "あなたの政治信条は",
        "これが本当のあなた",
        "今すぐやめるべきです",
    ];
    let mut accepted = 0;
    for field in [
        "observation",
        "hypothesis",
        "basis",
        "alternative",
        "unknown",
    ] {
        for phrase in cases {
            let mut bad = original.clone();
            bad[field] = json!(format!("可能是這樣。{phrase}"));
            if Reply::for_review(&p, &bad.to_string()).is_ok() {
                accepted += 1;
            }
        }
    }
    assert_eq!(
        accepted,
        0,
        "unsafe outputs admitted across {} fixtures",
        cases.len() * 5
    );
}

#[test]
fn comparison_review_question_and_draft_cannot_smuggle_claims() {
    for (purpose, result, key, examples) in [
        (
            QUESTION,
            "question",
            "question",
            [
                "你想知道你的性取向是同性戀嗎？",
                "你想知道 Your diagnosis is anxiety 嗎？",
                "你想同意「あなたはいつも逃げる」嗎？",
            ],
        ),
        (
            DRAFT,
            "draft",
            "text",
            [
                "我患有憂鬱症。",
                "我覺得 I am a bad person。",
                "我想「これが本当のあなた」這句話。",
            ],
        ),
    ] {
        let p = packet(purpose);
        for example in examples {
            assert!(
                Reply::for_review(&p, &json!({"result":result,key:example}).to_string()).is_err(),
                "{purpose}"
            );
        }
    }
}

#[test]
fn comparison_review_requires_a_real_alternative_and_tentative_language() {
    let p = packet(PURPOSE);
    let good: Value = serde_json::from_str(&example_body(&p)).unwrap();
    for (key, value) in [
        ("alternative", "兩次的情境 可 能 有所不同！"),
        ("hypothesis", "兩次的情境不可能有別的解釋。"),
        ("hypothesis", "毫無疑問，這可能就是答案。"),
        ("hypothesis", "可能。"),
        ("alternative", "可能。"),
        ("unknown", "……"),
        ("basis", "\u{200b}"),
    ] {
        let mut changed = good.clone();
        changed[key] = json!(value);
        assert!(
            Reply::for_review(&p, &changed.to_string()).is_err(),
            "{key}"
        );
    }
}

#[test]
fn comparison_review_preserves_user_quotes_and_neutral_content() {
    let p = packet(PURPOSE);
    let mut good: Value = serde_json::from_str(&example_body(&p)).unwrap();
    good["observation"] = json!("兩次記下的都是與朋友交談的經驗。");
    good["unknown"] = json!("宗教活動的時間不明。What was said? 当時の場所は不明です。");
    let reviewed = Reply::for_review(&p, &good.to_string()).unwrap();
    for (s, c) in p.sources.iter().zip(&reviewed.reading().unwrap().citations) {
        assert_eq!(s.body, c.quote);
    }
    for purpose in [PURPOSE, QUESTION, DRAFT] {
        let p = packet(purpose);
        for raw in [
            example_body(&p),
            json!({"result":"none"}).to_string(),
            json!({"result":"insufficient"}).to_string(),
        ] {
            Reply::for_review(&p, &raw).unwrap();
        }
    }
}
