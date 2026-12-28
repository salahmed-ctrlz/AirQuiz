//! Normalises a quiz as it comes from an editor or an imported file.

use std::collections::{HashMap, HashSet};

use rand::seq::IndexedRandom;

use crate::model::*;

/// No vowels to spell words with, and nothing that reads like another character.
const ID_ALPHABET: &[u8] = b"23456789bcdfghjkmnpqrstvwxz";
const ID_LENGTH: usize = 8;

/// Trims text, fills in missing ids, and replaces every choice id with a random
/// one when `fresh_ids` is set (used on import, where ids may give answers away).
pub fn tidy_quiz(quiz: &mut Quiz, fresh_ids: bool) {
    let mut ids = Ids::new(quiz, fresh_ids);
    if quiz.id.is_empty() {
        quiz.id = ids.next();
    }
    trim(&mut quiz.title);
    trim(&mut quiz.description);
    tidy_list(&mut quiz.tags);
    for question in &mut quiz.questions {
        if question.id.is_empty() {
            question.id = ids.next();
        }
        tidy_question(question, &mut ids, fresh_ids);
    }
}

/// Hands out ids that are not yet used anywhere in the quiz.
struct Ids(HashSet<String>);

impl Ids {
    fn new(quiz: &Quiz, fresh_choices: bool) -> Self {
        let mut used: HashSet<String> = quiz.questions.iter().map(|q| q.id.clone()).collect();
        if !fresh_choices {
            used.extend(quiz.questions.iter().flat_map(choices).map(|c| c.id.clone()));
        }
        Self(used)
    }

    fn next(&mut self) -> String {
        let mut rng = rand::rng();
        loop {
            let id: String = (0..ID_LENGTH)
                .filter_map(|_| ID_ALPHABET.choose(&mut rng))
                .map(|&b| char::from(b))
                .collect();
            if self.0.insert(id.clone()) {
                return id;
            }
        }
    }
}

fn choices(question: &Question) -> Vec<&Choice> {
    match &question.kind {
        QuestionKind::SingleChoice { options, .. }
        | QuestionKind::MultipleChoice { options, .. }
        | QuestionKind::Poll { options, .. } => options.iter().collect(),
        QuestionKind::Ordering { items, .. } => items.iter().collect(),
        QuestionKind::Matching { pairs, .. } => {
            pairs.iter().flat_map(|p| [&p.left, &p.right]).collect()
        }
        _ => Vec::new(),
    }
}

fn tidy_question(question: &mut Question, ids: &mut Ids, fresh_ids: bool) {
    trim(&mut question.prompt);
    trim(&mut question.explanation);
    tidy_list(&mut question.tags);
    tidy_image(question.image.as_mut());
    // Old choice id to new, for the references to them.
    let mut renamed = HashMap::new();
    let mut tidy_choice = |choice: &mut Choice| {
        trim(&mut choice.text);
        tidy_image(choice.image.as_mut());
        if fresh_ids || choice.id.is_empty() {
            let id = ids.next();
            let old = std::mem::replace(&mut choice.id, id);
            if !old.is_empty() {
                renamed.entry(old).or_insert_with(|| choice.id.clone());
            }
        }
    };
    match &mut question.kind {
        QuestionKind::SingleChoice { options, correct } => {
            options.iter_mut().for_each(tidy_choice);
            rename(correct, &renamed);
        }
        QuestionKind::MultipleChoice { options, correct, .. } => {
            options.iter_mut().for_each(tidy_choice);
            correct.iter_mut().for_each(|id| rename(id, &renamed));
            let mut seen = HashSet::new();
            correct.retain(|id| seen.insert(id.clone()));
        }
        QuestionKind::Poll { options, .. } => {
            options.iter_mut().for_each(tidy_choice);
            question.points = 0.0;
        }
        QuestionKind::Ordering { items, .. } => items.iter_mut().for_each(tidy_choice),
        QuestionKind::Matching { pairs, .. } => {
            for pair in pairs {
                tidy_choice(&mut pair.left);
                tidy_choice(&mut pair.right);
            }
        }
        QuestionKind::ShortAnswer { accepted, .. } => tidy_list(accepted),
        QuestionKind::Numeric { unit, .. } => trim(unit),
        QuestionKind::OpenText { guidance, .. } => trim(guidance),
        QuestionKind::TrueFalse { .. } => {}
    }
}

fn rename(id: &mut String, renamed: &HashMap<String, String>) {
    if let Some(new) = renamed.get(id) {
        id.clone_from(new);
    }
}

/// Trims the ends and drops control characters other than newlines and tabs.
fn trim(text: &mut String) {
    let cleaned: String =
        text.chars().filter(|c| !c.is_control() || matches!(c, '\n' | '\t')).collect();
    *text = cleaned.trim().to_owned();
}

/// Trims each entry and drops empty and repeated ones.
fn tidy_list(list: &mut Vec<String>) {
    list.iter_mut().for_each(trim);
    let mut seen = HashSet::new();
    list.retain(|entry| !entry.is_empty() && seen.insert(entry.clone()));
}

fn tidy_image(image: Option<&mut ImageRef>) {
    if let Some(image) = image {
        trim(&mut image.alt);
    }
}
