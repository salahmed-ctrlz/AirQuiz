use proptest::prelude::*;

use super::fixtures::*;
use super::*;

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

fn text(value: &str) -> Answer {
    Answer::Text { value: value.into() }
}

fn picks(list: &[&str]) -> Answer {
    Answer::Choices { ids: ids(list) }
}

fn marked(q: &Question, answer: &Answer) -> (Verdict, f64) {
    let grade = grade(q, Some(answer));
    (grade.verdict, grade.points)
}

fn multiple(partial_credit: bool) -> Question {
    question(
        "m",
        QuestionKind::MultipleChoice {
            options: choices(&["a", "b", "c", "d"]),
            correct: ids(&["o0", "o1", "o2"]),
            partial_credit,
        },
    )
}

fn short(accepted: &str, case_sensitive: bool, accent_sensitive: bool) -> Question {
    question(
        "s",
        QuestionKind::ShortAnswer {
            accepted: vec![accepted.into()],
            case_sensitive,
            accent_sensitive,
        },
    )
}

fn numeric(value: f64, tolerance: f64) -> Question {
    question("n", QuestionKind::Numeric { value, tolerance, unit: String::new() })
}

#[test]
fn multiple_choice_needs_the_exact_set_without_partial_credit() {
    let q = multiple(false);
    assert_eq!(marked(&q, &picks(&["o2", "o0", "o1"])), (Verdict::Correct, 2.0));
    assert_eq!(marked(&q, &picks(&["o0", "o1"])), (Verdict::Incorrect, 0.0));
    assert_eq!(marked(&q, &picks(&["o0", "o1", "o2", "o3"])), (Verdict::Incorrect, 0.0));
}

#[test]
fn partial_multiple_choice_subtracts_wrong_picks_and_never_goes_below_zero() {
    let q = multiple(true);
    assert_eq!(marked(&q, &picks(&["o0", "o1"])), (Verdict::Partial, 1.33));
    assert_eq!(marked(&q, &picks(&["o0", "o1", "o2", "o3"])), (Verdict::Partial, 1.33));
    assert_eq!(marked(&q, &picks(&["o0", "o3"])), (Verdict::Incorrect, 0.0));
    assert_eq!(marked(&q, &picks(&["o3"])), (Verdict::Incorrect, 0.0));
    assert_eq!(marked(&q, &picks(&["o0", "o0", "o0"])), (Verdict::Partial, 0.67));
}

#[test]
fn unanswered_is_blank() {
    for q in every_kind() {
        assert_eq!(grade(&q, None).verdict, Verdict::Blank);
    }
    let q = multiple(true);
    assert_eq!(marked(&q, &picks(&[])), (Verdict::Blank, 0.0));
    assert_eq!(marked(&short("x", false, false), &text(" \t\u{200B} ")).0, Verdict::Blank);
    let matching = &every_kind()[6];
    assert_eq!(marked(matching, &Answer::Pairs { pairs: vec![] }).0, Verdict::Blank);
}

#[test]
fn open_text_waits_for_the_teacher_and_polls_are_not_marked() {
    let all = every_kind();
    assert_eq!(marked(&all[7], &text("because")), (Verdict::Pending, 0.0));
    assert_eq!(marked(&all[7], &text("  \n ")), (Verdict::Blank, 0.0));
    let poll = grade(&all[8], Some(&Answer::Choice { id: "o0".into() }));
    assert_eq!((poll.verdict, poll.points, poll.max_points), (Verdict::Ungraded, 0.0, 0.0));
}

#[test]
fn short_answers_ignore_case_accents_and_spacing_by_default() {
    let q = short("École primaire", false, false);
    for given in ["ecole primaire", "  ÉCOLE   PRIMAIRE ", "E\u{301}cole primaire"] {
        assert_eq!(marked(&q, &text(given)).0, Verdict::Correct, "{given}");
    }
    assert_eq!(marked(&q, &text("ecoleprimaire")).0, Verdict::Incorrect);
}

#[test]
fn short_answers_can_require_case_and_accents() {
    assert_eq!(marked(&short("Été", true, false), &text("ete")).0, Verdict::Incorrect);
    assert_eq!(marked(&short("Été", true, false), &text("Ete")).0, Verdict::Correct);
    assert_eq!(marked(&short("Été", false, true), &text("ete")).0, Verdict::Incorrect);
    assert_eq!(marked(&short("Été", false, true), &text("ÉTÉ")).0, Verdict::Correct);
}

#[test]
fn arabic_marks_tatweel_and_letter_forms_are_forgiven() {
    for (accepted, given) in [
        ("مُحَمَّد", "محمد"),
        ("محمد", "محـــمد"),
        ("أحمد", "احمد"),
        ("إسلام", "اسلام"),
        ("آمال", "امال"),
        ("مستشفى", "مستشفي"),
        ("مدرسة", "مدرسه"),
        ("١٩٦٢", "1962"),
    ] {
        let q = short(accepted, false, false);
        assert_eq!(marked(&q, &text(given)).0, Verdict::Correct, "{accepted} / {given}");
    }
}

#[test]
fn folding_keeps_letters_that_only_look_accented() {
    for (accepted, given) in [("мой", "мои"), ("が", "か"), ("की", "क")] {
        let q = short(accepted, false, false);
        assert_eq!(marked(&q, &text(given)).0, Verdict::Incorrect, "{accepted} / {given}");
    }
}

#[test]
fn phone_punctuation_and_compatibility_forms_match() {
    let q = short("l'eau", false, false);
    assert_eq!(marked(&q, &text("L’eau")).0, Verdict::Correct);
    assert_eq!(marked(&short("x2", false, false), &text("x²")).0, Verdict::Correct);
    assert_eq!(marked(&short("strasse", false, false), &text("Straße")).0, Verdict::Correct);
}

#[test]
fn numbers_use_an_absolute_tolerance() {
    let q = numeric(3.14, 0.01);
    for (given, verdict) in [
        (3.13, Verdict::Correct),
        (3.15, Verdict::Correct),
        (3.151, Verdict::Incorrect),
        (f64::NAN, Verdict::Incorrect),
        (f64::INFINITY, Verdict::Incorrect),
    ] {
        assert_eq!(marked(&q, &Answer::Number { value: given }).0, verdict, "{given}");
    }
    let sum = Answer::Number { value: 0.1 + 0.2 };
    assert_eq!(marked(&numeric(0.3, 0.0), &sum).0, Verdict::Correct);
}

#[test]
fn ordering_partial_credit_counts_items_in_place() {
    let q = &every_kind()[5];
    let order = |list: &[&str]| Answer::Order { ids: ids(list) };
    assert_eq!(marked(q, &order(&["o0", "o1", "o3", "o2"])), (Verdict::Partial, 1.0));
    assert_eq!(marked(q, &order(&["o1", "o2", "o3", "o0"])), (Verdict::Incorrect, 0.0));
    assert_eq!(marked(q, &order(&["o0", "o0", "o0", "o0"])), (Verdict::Partial, 0.5));
}

#[test]
fn identical_ordering_items_are_interchangeable() {
    let items = choices(&["B", "A", "N", "A"]);
    let q = question("o", QuestionKind::Ordering { items, partial_credit: false });
    let swapped = Answer::Order { ids: ids(&["o0", "o3", "o2", "o1"]) };
    assert_eq!(marked(&q, &swapped).0, Verdict::Correct);
}

#[test]
fn matching_partial_credit_counts_right_pairs() {
    let q = &every_kind()[6];
    let matched = |list: &[(&str, &str)]| Answer::Pairs {
        pairs: list.iter().map(|(l, r)| (l.to_string(), r.to_string())).collect(),
    };
    assert_eq!(marked(q, &matched(&[("l0", "r0"), ("l1", "r2")])), (Verdict::Partial, 0.67));
    let repeated = matched(&[("l0", "r0"), ("l0", "r0"), ("l0", "r0")]);
    assert_eq!(marked(q, &repeated), (Verdict::Partial, 0.67));
}

#[test]
fn accepts_rejects_wrong_shapes_and_unknown_or_repeated_ids() {
    let all = every_kind();
    let order = |list: &[&str]| Answer::Order { ids: ids(list) };
    let pair = |list: &[(&str, &str)]| Answer::Pairs {
        pairs: list.iter().map(|(l, r)| (l.to_string(), r.to_string())).collect(),
    };
    assert!(accepts(&all[0], &Answer::Choice { id: "o1".into() }));
    assert!(!accepts(&all[0], &Answer::Choice { id: "zz".into() }));
    assert!(!accepts(&all[0], &picks(&["o1"])));
    assert!(!accepts(&all[1], &picks(&["o0", "o0"])));
    assert!(!accepts(&all[1], &picks(&["o0", "zz"])));
    assert!(accepts(&all[5], &order(&["o3", "o2", "o1", "o0"])));
    assert!(!accepts(&all[5], &order(&["o0", "o1", "o2"])));
    assert!(!accepts(&all[5], &order(&["o0", "o1", "o2", "o2"])));
    assert!(accepts(&all[6], &pair(&[("l0", "r1")])));
    assert!(!accepts(&all[6], &pair(&[("l0", "r1"), ("l0", "r2")])));
    assert!(!accepts(&all[6], &pair(&[("l0", "r1"), ("l1", "r1")])));
    assert!(!accepts(&all[6], &pair(&[("r0", "l0")])));
    assert!(!accepts(&all[4], &Answer::Number { value: f64::NAN }));
    assert!(!accepts(&all[2], &text("true")));
}

#[test]
fn text_length_is_counted_in_characters() {
    let all = every_kind();
    assert!(accepts(&all[7], &text(&"é".repeat(20))));
    assert!(!accepts(&all[7], &text(&"é".repeat(21))));
    assert!(accepts(&all[3], &text(&"a".repeat(500))));
    assert!(!accepts(&all[3], &text(&"a".repeat(501))));
}

#[test]
fn solutions_read_naturally() {
    let texts: Vec<String> = every_kind().iter().map(|q| solution(q).text).collect();
    assert_eq!(
        texts,
        [
            "Paris",
            "2, 3, 5",
            "True",
            "École / school",
            "3.14 ± 0.01 m",
            "A → B → C → D",
            "France – Paris; Spain – Madrid; Italy – Rome",
            "",
            "",
        ]
    );
}

#[test]
fn the_solutions_own_answer_earns_full_marks() {
    for q in every_kind() {
        let Some(answer) = solution(&q).answer else { continue };
        assert!(accepts(&q, &answer), "{}", q.id);
        assert_eq!(marked(&q, &answer), (Verdict::Correct, 2.0), "{}", q.id);
    }
}

fn any_answer() -> impl Strategy<Value = Answer> {
    let id = "[olr][0-4]";
    prop_oneof![
        id.prop_map(|id| Answer::Choice { id }),
        prop::collection::vec(id, 0..6).prop_map(|ids| Answer::Choices { ids }),
        any::<bool>().prop_map(|value| Answer::Bool { value }),
        ".{0,40}".prop_map(|value| Answer::Text { value }),
        any::<f64>().prop_map(|value| Answer::Number { value }),
        prop::collection::vec(id, 0..6).prop_map(|ids| Answer::Order { ids }),
        prop::collection::vec((id, id), 0..6).prop_map(|pairs| Answer::Pairs { pairs }),
    ]
}

proptest! {
    #[test]
    fn any_answer_stays_within_bounds(answer in any_answer(), index in 0usize..9, points in 0.0f64..1000.0) {
        let mut q = every_kind().swap_remove(index);
        q.points = points;
        let grade = grade(&q, Some(&answer));
        prop_assert!(grade.points >= 0.0 && grade.points <= grade.max_points);
    }

    #[test]
    fn normalising_twice_changes_nothing(value in "\\PC{0,30}", case: bool, accents: bool) {
        let once = normalise_answer(&value, case, accents);
        prop_assert_eq!(normalise_answer(&once, case, accents), once);
    }
}
