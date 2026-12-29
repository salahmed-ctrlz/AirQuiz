//! Builds each participant's own paper.

#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};

use rand::Rng;
use rand::seq::{SliceRandom, index};

use crate::grading::same_content;
use crate::model::*;

/// Reshuffles tried before an ordering list is rotated out of its solved order.
const RESHUFFLES: usize = 16;

/// Picks and orders questions and options for one participant.
/// Ordering and matching items are always shuffled, whatever the settings.
///
/// Live mode always asks every question in quiz order, with the options in quiz
/// order too: the class moves through them together, and "B" on the projector has
/// to be "B" on every phone. Poll options keep their order, which is often a
/// scale.
pub fn plan<R: Rng + ?Sized>(questions: &[Question], settings: &SessionSettings, rng: &mut R) -> PaperPlan {
    let picked = pick(questions.len(), settings, rng);
    let shuffle = settings.shuffle_options && settings.mode != SessionMode::Live;
    let items = picked.into_iter().map(|i| plan_item(&questions[i], shuffle, rng)).collect();
    PaperPlan { items }
}

/// Turns a plan into what the participant sees. Never includes answers.
pub fn render(questions: &[Question], plan: &PaperPlan) -> Vec<PaperQuestion> {
    let by_id: HashMap<&str, &Question> = questions.iter().map(|q| (q.id.as_str(), q)).collect();
    plan.items
        .iter()
        .filter_map(|item| Some(render_question(by_id.get(item.question_id.as_str())?, item)))
        .collect()
}

/// Indices of the questions on one paper, in display order.
fn pick<R: Rng + ?Sized>(total: usize, settings: &SessionSettings, rng: &mut R) -> Vec<usize> {
    if settings.mode == SessionMode::Live {
        return (0..total).collect();
    }
    let amount = settings.questions_per_participant.map_or(total, |n| total.min(n as usize));
    let mut picked: Vec<usize> = if amount < total {
        index::sample(rng, total, amount).into_iter().collect()
    } else {
        (0..total).collect()
    };
    if settings.shuffle_questions {
        picked.shuffle(rng);
    } else {
        picked.sort_unstable();
    }
    picked
}

fn plan_item<R: Rng + ?Sized>(question: &Question, shuffle: bool, rng: &mut R) -> PaperPlanItem {
    let mut item = PaperPlanItem { question_id: question.id.clone(), order: vec![], right_order: vec![] };
    match &question.kind {
        QuestionKind::SingleChoice { options, .. } | QuestionKind::MultipleChoice { options, .. } => {
            item.order = ids(options.iter());
            if shuffle {
                item.order.shuffle(rng);
            }
        }
        QuestionKind::Poll { options, .. } => item.order = ids(options.iter()),
        QuestionKind::Ordering { items, .. } => item.order = unsolved_order(items, rng),
        QuestionKind::Matching { pairs, .. } => {
            // Shuffled independently: forcing the sides apart would itself be a clue.
            item.order = ids(pairs.iter().map(|p| &p.left));
            item.order.shuffle(rng);
            item.right_order = ids(pairs.iter().map(|p| &p.right));
            item.right_order.shuffle(rng);
        }
        QuestionKind::TrueFalse { .. }
        | QuestionKind::ShortAnswer { .. }
        | QuestionKind::Numeric { .. }
        | QuestionKind::OpenText { .. } => {}
    }
    item
}

fn ids<'a>(choices: impl Iterator<Item = &'a Choice>) -> Vec<String> {
    choices.map(|c| c.id.clone()).collect()
}

/// A shuffled order that does not already look solved.
fn unsolved_order<R: Rng + ?Sized>(items: &[Choice], rng: &mut R) -> Vec<String> {
    let mut shuffled: Vec<&Choice> = items.iter().collect();
    let solved = |order: &[&Choice]| order.iter().zip(items).all(|(shown, item)| same_content(shown, item));
    let solvable = items.windows(2).any(|w| !same_content(&w[0], &w[1]));
    shuffled.shuffle(rng);
    if solvable {
        for _ in 0..RESHUFFLES {
            if !solved(&shuffled) {
                break;
            }
            shuffled.shuffle(rng);
        }
        // Rotating a solved list with two distinct items always unsolves it.
        if solved(&shuffled) {
            shuffled.rotate_left(1);
        }
    }
    ids(shuffled.into_iter())
}

/// The choices named by `order`; unknown and repeated ids are skipped.
fn arranged<'a>(choices: impl Iterator<Item = &'a Choice>, order: &[String]) -> Vec<Choice> {
    let by_id: HashMap<&str, &Choice> = choices.map(|c| (c.id.as_str(), c)).collect();
    let mut seen = HashSet::new();
    order
        .iter()
        .filter(|id| seen.insert(id.as_str()))
        .filter_map(|id| by_id.get(id.as_str()).map(|c| (*c).clone()))
        .collect()
}

fn render_question(question: &Question, item: &PaperPlanItem) -> PaperQuestion {
    let order = &item.order;
    let (points, kind) = match &question.kind {
        QuestionKind::SingleChoice { options, .. } => {
            (question.points, PaperKind::SingleChoice { options: arranged(options.iter(), order) })
        }
        QuestionKind::MultipleChoice { options, .. } => {
            (question.points, PaperKind::MultipleChoice { options: arranged(options.iter(), order) })
        }
        QuestionKind::TrueFalse { .. } => (question.points, PaperKind::TrueFalse),
        QuestionKind::ShortAnswer { .. } => (question.points, PaperKind::ShortAnswer),
        QuestionKind::Numeric { unit, .. } => (question.points, PaperKind::Numeric { unit: unit.clone() }),
        QuestionKind::Ordering { items, .. } => {
            (question.points, PaperKind::Ordering { items: arranged(items.iter(), order) })
        }
        QuestionKind::Matching { pairs, .. } => (
            question.points,
            PaperKind::Matching {
                left: arranged(pairs.iter().map(|p| &p.left), order),
                right: arranged(pairs.iter().map(|p| &p.right), &item.right_order),
            },
        ),
        QuestionKind::OpenText { max_chars, .. } => {
            (question.points, PaperKind::OpenText { max_chars: *max_chars })
        }
        QuestionKind::Poll { options, multiple } => {
            (0.0, PaperKind::Poll { options: arranged(options.iter(), order), multiple: *multiple })
        }
    };
    PaperQuestion {
        id: question.id.clone(),
        prompt: question.prompt.clone(),
        image: question.image.clone(),
        points,
        kind,
    }
}
