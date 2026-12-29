use std::collections::BTreeSet;

use proptest::prelude::*;
use rand::SeedableRng;
use rand::rngs::StdRng;

use super::*;
use crate::grading::fixtures::*;

fn settings(per_participant: Option<u32>, shuffle_questions: bool) -> SessionSettings {
    SessionSettings {
        questions_per_participant: per_participant,
        shuffle_questions,
        ..SessionSettings::default()
    }
}

fn rng(seed: u64) -> StdRng {
    StdRng::seed_from_u64(seed)
}

fn question_ids(plan: &PaperPlan) -> Vec<&str> {
    plan.items.iter().map(|i| i.question_id.as_str()).collect()
}

fn texts(choices: &[Choice]) -> Vec<&str> {
    choices.iter().map(|c| c.text.as_str()).collect()
}

#[test]
fn a_subset_keeps_quiz_order_when_questions_are_not_shuffled() {
    let questions = every_kind();
    let mut seen = BTreeSet::new();
    let mut rng = rng(1);
    for _ in 0..200 {
        let plan = plan(&questions, &settings(Some(4), false), &mut rng);
        let ids = question_ids(&plan);
        assert_eq!(ids.len(), 4);
        assert!(ids.windows(2).all(|w| w[0] < w[1]), "{ids:?}");
        seen.extend(ids.iter().map(|s| s.to_string()));
    }
    assert_eq!(seen.len(), questions.len(), "every question can be drawn");
}

#[test]
fn participants_get_different_papers() {
    let questions = every_kind();
    let mut rng = rng(2);
    let papers: BTreeSet<String> =
        (0..50).map(|_| question_ids(&plan(&questions, &settings(None, true), &mut rng)).join(",")).collect();
    assert!(papers.len() > 40);
}

#[test]
fn live_mode_asks_everything_in_quiz_order() {
    let questions = every_kind();
    let live = SessionSettings { mode: SessionMode::Live, ..settings(Some(2), true) };
    let plan = plan(&questions, &live, &mut rng(3));
    assert_eq!(plan.items.len(), questions.len());
    assert!(question_ids(&plan).windows(2).all(|w| w[0] < w[1]));
}

#[test]
fn live_mode_gives_every_phone_the_same_letters_as_the_projector() {
    let questions = every_kind();
    let live = SessionSettings { mode: SessionMode::Live, shuffle_options: true, ..settings(None, true) };
    for seed in 0..20 {
        assert_eq!(plan(&questions, &live, &mut rng(seed)).items[0].order, ["o0", "o1", "o2"]);
    }
}

#[test]
fn options_stay_put_when_shuffling_is_off_but_ordering_and_matching_still_move() {
    let questions = every_kind();
    let fixed = SessionSettings { shuffle_options: false, ..settings(None, false) };
    let mut rng = rng(4);
    let mut ordering = BTreeSet::new();
    let mut matching = BTreeSet::new();
    for _ in 0..100 {
        let plan = plan(&questions, &fixed, &mut rng);
        assert_eq!(plan.items[0].order, ["o0", "o1", "o2"]);
        ordering.insert(plan.items[5].order.clone());
        matching.insert(plan.items[6].right_order.clone());
    }
    assert!(ordering.len() > 10);
    assert_eq!(matching.len(), 6);
}

#[test]
fn an_ordering_question_is_never_shown_solved() {
    for items in [vec!["1", "2"], vec!["A", "A", "B"], vec!["a", "b", "c"]] {
        let kind = QuestionKind::Ordering { items: choices(&items), partial_credit: false };
        let questions = [question("o", kind)];
        let mut rng = rng(5);
        for _ in 0..500 {
            let paper = render(&questions, &plan(&questions, &settings(None, true), &mut rng));
            let PaperKind::Ordering { items: shown } = &paper[0].kind else { panic!() };
            assert_eq!(shown.len(), items.len());
            assert_ne!(texts(shown), items);
        }
    }
}

#[test]
fn an_ordering_question_with_nothing_to_order_still_renders() {
    for items in [vec![], vec!["only"], vec!["same", "same"]] {
        let kind = QuestionKind::Ordering { items: choices(&items), partial_credit: false };
        let questions = [question("o", kind)];
        let plan = plan(&questions, &settings(None, true), &mut rng(6));
        assert_eq!(plan.items[0].order.len(), items.len());
    }
}

#[test]
fn matching_sides_do_not_line_up_by_position() {
    let pairs = pairs(&[("1", "a"), ("2", "b"), ("3", "c"), ("4", "d")]);
    let questions = [question("m", QuestionKind::Matching { pairs, partial_credit: true })];
    let mut rng = rng(7);
    let rounds = 4000;
    let mut aligned = 0;
    for _ in 0..rounds {
        let item = &plan(&questions, &settings(None, true), &mut rng).items[0];
        aligned += item.order.iter().zip(&item.right_order).filter(|(l, r)| l[1..] == r[1..]).count();
    }
    // Independent shuffles line up one pair per paper on average.
    let mean = aligned as f64 / f64::from(rounds);
    assert!((0.9..1.1).contains(&mean), "{mean}");
}

#[test]
fn papers_carry_no_answers() {
    let mut questions = every_kind();
    for q in &mut questions {
        q.explanation = "SECRET-explanation".into();
        q.tags = vec!["SECRET-tag".into()];
        match &mut q.kind {
            QuestionKind::ShortAnswer { accepted, .. } => *accepted = vec!["SECRET-word".into()],
            QuestionKind::Numeric { value, tolerance, .. } => (*value, *tolerance) = (8675.309, 7.25),
            QuestionKind::OpenText { guidance, .. } => *guidance = "SECRET-guidance".into(),
            _ => {}
        }
    }
    let paper = render(&questions, &plan(&questions, &settings(None, true), &mut rng(8)));
    let json = serde_json::to_string(&paper).unwrap();
    for secret in ["SECRET", "8675", "7.25", "correct", "accepted", "tolerance", "partial"] {
        assert!(!json.contains(secret), "{secret} leaked: {json}");
    }
    for q in &paper {
        let value = serde_json::to_value(q).unwrap();
        let keys: Vec<&str> = value.as_object().unwrap().keys().map(String::as_str).collect();
        let allowed = [
            "id",
            "prompt",
            "image",
            "points",
            "type",
            "options",
            "items",
            "left",
            "right",
            "unit",
            "max_chars",
            "multiple",
        ];
        assert!(keys.iter().all(|k| allowed.contains(k)), "{keys:?}");
    }
}

#[test]
fn rendering_skips_ids_it_does_not_know() {
    let questions = every_kind();
    let item = |question: &str, order: &[&str]| PaperPlanItem {
        question_id: question.into(),
        order: order.iter().map(|s| s.to_string()).collect(),
        right_order: vec!["nope".into()],
    };
    let stale = PaperPlan {
        items: vec![item("gone", &[]), item("q0", &["o2", "zz", "o2", "o0"]), item("q6", &["l1"])],
    };
    let paper = render(&questions, &stale);
    assert_eq!(paper.len(), 2);
    let PaperKind::SingleChoice { options } = &paper[0].kind else { panic!() };
    assert_eq!(texts(options), ["Nice", "Paris"]);
    let PaperKind::Matching { left, right } = &paper[1].kind else { panic!() };
    assert_eq!((left.len(), right.len()), (1, 0));
}

proptest! {
    #[test]
    fn a_plan_is_a_permutation_of_a_subset(seed: u64, per in prop::option::of(0u32..20), shuffle: bool) {
        let questions = every_kind();
        let settings = settings(per, shuffle);
        let made = plan(&questions, &settings, &mut rng(seed));
        let expected = per.map_or(questions.len(), |n| questions.len().min(n as usize));
        prop_assert_eq!(made.items.len(), expected);
        let unique: BTreeSet<&str> = question_ids(&made).into_iter().collect();
        prop_assert_eq!(unique.len(), expected);
        let paper = render(&questions, &made);
        prop_assert_eq!(paper.len(), expected);
        prop_assert_eq!(&paper, &render(&questions, &made));
        prop_assert_eq!(&made, &plan(&questions, &settings, &mut rng(seed)));
        for item in &made.items {
            let q = questions.iter().find(|q| q.id == item.question_id).unwrap();
            let count = match &q.kind {
                QuestionKind::SingleChoice { options, .. }
                | QuestionKind::MultipleChoice { options, .. }
                | QuestionKind::Poll { options, .. } => options.len(),
                QuestionKind::Ordering { items, .. } => items.len(),
                QuestionKind::Matching { pairs, .. } => pairs.len(),
                _ => 0,
            };
            prop_assert_eq!(item.order.iter().collect::<BTreeSet<_>>().len(), count);
        }
    }
}
