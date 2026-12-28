use std::collections::{BTreeMap, BTreeSet};

use super::*;
use crate::grading::fixtures::*;
use crate::grading::{grade, solution};
use crate::model::*;
use crate::protocol::IssueCode::{self, *};

fn quiz(questions: Vec<Question>) -> Quiz {
    Quiz {
        id: "quiz".into(),
        title: "Title".into(),
        description: String::new(),
        tags: vec![],
        questions,
        created_at: 0,
        updated_at: 0,
    }
}

fn valid() -> Quiz {
    let mut questions = every_kind();
    questions[8].points = 0.0;
    quiz(questions)
}

fn found(result: Result<(), Vec<crate::protocol::Issue>>) -> Vec<(String, IssueCode)> {
    result.err().unwrap_or_default().into_iter().map(|i| (i.path, i.code)).collect()
}

fn issue(path: &str, code: IssueCode) -> (String, IssueCode) {
    (path.into(), code)
}

/// The issues of a quiz whose only question has this kind.
fn kind_issues(kind: QuestionKind) -> Vec<(String, IssueCode)> {
    found(check_quiz(&quiz(vec![question("q", kind)])))
}

fn single(texts: &[&str], correct: &str) -> QuestionKind {
    QuestionKind::SingleChoice { options: choices(texts), correct: correct.into() }
}

fn field(id: &str, required: bool, options: &[&str]) -> JoinField {
    JoinField {
        id: id.into(),
        label: id.to_uppercase(),
        required,
        choices: options.iter().map(|s| s.to_string()).collect(),
    }
}

fn values(list: &[(&str, &str)]) -> BTreeMap<String, String> {
    list.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

#[test]
fn a_quiz_with_every_kind_is_valid() {
    assert_eq!(found(check_quiz(&valid())), []);
}

#[test]
fn reports_title_prompt_points_and_time_limit() {
    let mut bad = valid();
    bad.title = "  ".into();
    bad.questions[0].prompt = "x".repeat(4001);
    bad.questions[1].points = f64::NAN;
    bad.questions[2].points = 1000.5;
    bad.questions[3].time_limit_s = Some(4);
    bad.questions[4].id = "q0".into();
    assert_eq!(
        found(check_quiz(&bad)),
        [
            issue("title", Required),
            issue("questions.0.prompt", TooLong),
            issue("questions.1.points", OutOfRange),
            issue("questions.2.points", OutOfRange),
            issue("questions.3.time_limit_s", OutOfRange),
            issue("questions.4.id", Duplicate),
        ]
    );
    assert_eq!(found(check_quiz(&quiz(vec![]))), [issue("questions", TooFew)]);
}

#[test]
fn choice_questions_need_distinct_options_and_a_known_answer() {
    assert_eq!(kind_issues(single(&["a"], "o0")), [issue("questions.0.options", TooFew)]);
    assert_eq!(
        kind_issues(single(&["a", "a", ""], "")),
        [
            issue("questions.0.options.2.text", Required),
            issue("questions.0.options.1.text", Duplicate),
            issue("questions.0.correct", NoCorrectAnswer),
        ]
    );
    assert_eq!(kind_issues(single(&["a", "b"], "o9")), [issue("questions.0.correct", UnknownReference)]);
    assert_eq!(kind_issues(single(&["CO", "Co"], "o0")), []);
}

#[test]
fn pictures_can_replace_text_and_tell_options_apart() {
    let picture = |id: &str| Some(ImageRef { id: id.into(), alt: String::new(), width: 1, height: 1 });
    let mut options = choices(&["", ""]);
    options[0].image = picture("a.png");
    options[1].image = picture("b.png");
    let distinct = QuestionKind::SingleChoice { options: options.clone(), correct: "o0".into() };
    assert_eq!(kind_issues(distinct), []);
    options[1].image = picture("a.png");
    let same = QuestionKind::SingleChoice { options, correct: "o0".into() };
    assert_eq!(kind_issues(same), [issue("questions.0.options.1.text", Duplicate)]);
}

#[test]
fn other_kinds_have_their_own_limits() {
    let numeric = QuestionKind::Numeric { value: f64::INFINITY, tolerance: -1.0, unit: String::new() };
    assert_eq!(
        kind_issues(numeric),
        [issue("questions.0.value", OutOfRange), issue("questions.0.tolerance", OutOfRange)]
    );
    let short = QuestionKind::ShortAnswer {
        accepted: vec![],
        case_sensitive: false,
        accent_sensitive: false,
    };
    assert_eq!(kind_issues(short), [issue("questions.0.accepted", NoCorrectAnswer)]);
    let ordering = QuestionKind::Ordering { items: choices(&["a"; 13]), partial_credit: false };
    assert_eq!(kind_issues(ordering), [issue("questions.0.items", TooMany)]);
    let matching = QuestionKind::Matching {
        pairs: pairs(&[("a", "x"), ("b", "x")]),
        partial_credit: false,
    };
    assert_eq!(kind_issues(matching), [], "two items may share a match");
}

#[test]
fn tidy_trims_drops_empties_and_zeroes_poll_points() {
    let mut messy = valid();
    messy.title = "  Title\u{0} \r\n".into();
    messy.tags = vec![" a ".into(), "a".into(), "  ".into()];
    messy.questions[8].points = 5.0;
    tidy_quiz(&mut messy, false);
    assert_eq!(messy.title, "Title");
    assert_eq!(messy.tags, ["a"]);
    assert_eq!(messy.questions[8].points, 0.0);
}

#[test]
fn tidy_fills_missing_ids_and_keeps_existing_ones() {
    let mut messy = valid();
    messy.questions[0].id.clear();
    let QuestionKind::SingleChoice { options, .. } = &mut messy.questions[0].kind else { panic!() };
    options[2].id.clear();
    tidy_quiz(&mut messy, false);
    assert_eq!(messy.questions[0].id.len(), 8);
    let QuestionKind::SingleChoice { options, .. } = &messy.questions[0].kind else { panic!() };
    assert_eq!((options[0].id.as_str(), options[2].id.len()), ("o0", 8));
    assert_eq!(found(check_quiz(&messy)), []);
}

#[test]
fn fresh_ids_keep_every_answer_correct() {
    let original = valid();
    let mut renamed = original.clone();
    tidy_quiz(&mut renamed, true);
    assert_eq!(found(check_quiz(&renamed)), []);
    let mut ids = BTreeSet::new();
    for (before, after) in original.questions.iter().zip(&renamed.questions) {
        assert_eq!(solution(before).text, solution(after).text);
        if let Some(answer) = solution(after).answer {
            assert_eq!(grade(after, Some(&answer)).points, after.points);
        }
        let json = serde_json::to_value(&after.kind).unwrap();
        let lists = [json.get("options"), json.get("items"), json.get("pairs")];
        for entry in lists.into_iter().flatten().flat_map(|l| l.as_array().unwrap()) {
            for choice in [Some(entry), entry.get("left"), entry.get("right")].into_iter().flatten() {
                if let Some(id) = choice.get("id").and_then(|id| id.as_str()) {
                    assert_eq!(id.len(), 8);
                    assert!(id.chars().all(|c| !"01ilouy".contains(c)), "{id}");
                    assert!(ids.insert(id.to_owned()), "{id} repeated");
                }
            }
        }
    }
    assert_eq!(ids.len(), 19);
}

#[test]
fn settings_limits() {
    assert_eq!(found(check_settings(&SessionSettings::default(), 5)), []);
    let bad = SessionSettings {
        duration_minutes: Some(0),
        capacity: 2001,
        live_seconds: 3,
        pass_percent: Some(101),
        questions_per_participant: Some(6),
        join_fields: vec![field("class", true, &["A", "A"]), field("class", false, &[])],
        ..SessionSettings::default()
    };
    assert_eq!(
        found(check_settings(&bad, 5)),
        [
            issue("duration_minutes", OutOfRange),
            issue("capacity", OutOfRange),
            issue("live_seconds", OutOfRange),
            issue("pass_percent", OutOfRange),
            issue("questions_per_participant", OutOfRange),
            issue("join_fields.0.choices.1", Duplicate),
            issue("join_fields.1.id", Duplicate),
        ]
    );
    let many = SessionSettings {
        join_fields: (0..7).map(|i| field(&format!("f{i}"), false, &[])).collect(),
        ..SessionSettings::default()
    };
    assert_eq!(found(check_settings(&many, 5)), [issue("join_fields", TooMany)]);
}

#[test]
fn joining_cleans_the_name_and_values() {
    let fields = [field("class", true, &["3A", "3B"]), field("number", false, &[])];
    let given = values(&[("class", " 3A "), ("number", "12\n34"), ("admin", "yes")]);
    let (name, cleaned) = check_join(&fields, "  Amina\t \u{202E}B.\u{0007} ", &given).unwrap();
    assert_eq!(name, "Amina B.");
    assert_eq!(cleaned, values(&[("class", "3A"), ("number", "12 34")]));
}

#[test]
fn joining_reports_what_is_missing_or_wrong() {
    let fields = [field("class", true, &["3A"]), field("number", true, &[])];
    let check = |name: &str, given: &[(&str, &str)]| {
        found(check_join(&fields, name, &values(given)).map(|_| ()))
    };
    assert_eq!(
        check("\u{200D} \u{200B}", &[("class", "9Z")]),
        [
            issue("name", Required),
            issue("fields.class", UnknownReference),
            issue("fields.number", Required),
        ]
    );
    let long = "é".repeat(81);
    assert_eq!(check(&long, &[("class", "3A"), ("number", "1")]), [issue("name", TooLong)]);
    assert_eq!(check(&long[..160], &[("class", "3A"), ("number", "1")]), []);
}

#[test]
fn identity_ignores_case_spacing_and_unicode_form() {
    let key = |name: &str, class: &str| identity_key(name, &values(&[("class", class)]));
    assert_eq!(key("Zoé  Martin", "3a"), key(" ZOE\u{301} martin ", "3A"));
    assert_eq!(identity_key("a", &values(&[("class", "")])), identity_key("A", &values(&[])));
    assert_ne!(key("Zoé", "3a"), key("Zoe", "3a"));
    assert_ne!(key("Zoé", "3a"), key("Zoé", "3b"));
}

#[test]
fn identity_cannot_be_forged_across_parts() {
    let honest = identity_key("sam", &values(&[("a", "1"), ("b", "2")]));
    for forged in [
        identity_key("sam", &values(&[("a", "1\"],[\"b\",\"2")])),
        identity_key("sam\",[[\"a\",\"1", &values(&[("b", "2")])),
        identity_key("sam", &values(&[("a", "12")])),
    ] {
        assert_ne!(honest, forged);
    }
}
