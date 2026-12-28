//! Aiken: question text, lettered options, then `ANSWER: B`.

use super::FormatError;
use super::sink::{self, Sink};
use crate::model::*;

/// `B. Paris` or `B) Paris`.
pub(super) fn option_line(line: &str) -> Option<(char, &str)> {
    let mut chars = line.trim().chars();
    let letter = chars.next().filter(char::is_ascii_uppercase)?;
    let rest = chars.as_str().strip_prefix(['.', ')'])?;
    rest.starts_with(char::is_whitespace).then(|| (letter, rest.trim()))
}

pub(super) fn answer_letter(line: &str) -> Option<char> {
    let line = line.trim();
    let head = line.get(..6).filter(|h| h.eq_ignore_ascii_case("ANSWER"))?;
    let rest = line[head.len()..].trim_start().strip_prefix(':')?.trim();
    let mut chars = rest.chars();
    let letter = chars.next()?.to_ascii_uppercase();
    (chars.next().is_none() && letter.is_ascii_uppercase()).then_some(letter)
}

#[derive(Default)]
struct Block {
    prompt: Vec<String>,
    options: Vec<String>,
}

impl Block {
    fn next_letter(&self) -> Option<char> {
        u8::try_from(self.options.len()).ok().filter(|&n| n < 26).map(|n| char::from(b'A' + n))
    }
}

pub(super) fn read(text: &str, title: &str, sink: &mut Sink) -> Result<Quiz, FormatError> {
    let mut questions = Vec::new();
    let mut block = Block::default();
    let mut number = 1;
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if let Some(answer) = answer_letter(line) {
            let done = std::mem::take(&mut block);
            let options: Vec<Choice> = done.options.into_iter().map(sink::choice).collect();
            let index = usize::from(answer as u8 - b'A');
            let correct = options.get(index).map(|o| o.id.clone()).unwrap_or_default();
            let question =
                sink::question(done.prompt.join("\n"), QuestionKind::SingleChoice { options, correct });
            sink.push(&mut questions, number, question);
            number += 1;
            continue;
        }
        let option = option_line(line).filter(|(letter, _)| {
            !block.prompt.is_empty() && Some(*letter) == block.next_letter()
        });
        match option {
            Some((_, text)) => block.options.push(text.to_string()),
            None => {
                if !block.options.is_empty() {
                    sink.warn(number, "question left out: it has no ANSWER line");
                    number += 1;
                    block = Block::default();
                }
                block.prompt.push(line.to_string());
            }
        }
    }
    if !block.prompt.is_empty() {
        sink.warn(number, "question left out: it has no ANSWER line");
    }
    Ok(sink::quiz(title, questions))
}

pub(super) fn write(quiz: &Quiz, sink: &mut Sink) -> Vec<u8> {
    let one_line = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out = String::new();
    for (at, q) in (1..).zip(&quiz.questions) {
        let (options, answer): (Vec<String>, Option<usize>) = match &q.kind {
            QuestionKind::SingleChoice { options, correct } => (
                options.iter().map(|o| one_line(&o.text)).collect(),
                options.iter().position(|o| &o.id == correct),
            ),
            QuestionKind::TrueFalse { correct } => {
                sink.warn(at, "written as a two-option question: Aiken has no true or false type");
                (vec!["True".into(), "False".into()], Some(usize::from(!correct)))
            }
            _ => {
                sink.warn(at, "question left out: Aiken only holds single choice questions");
                continue;
            }
        };
        let Some(answer) = answer.filter(|_| options.len() <= 26) else {
            sink.warn(at, "question left out: Aiken needs one correct answer among at most 26");
            continue;
        };
        let has_images = q.image.is_some()
            || matches!(&q.kind, QuestionKind::SingleChoice { options, .. } if options.iter().any(|o| o.image.is_some()));
        if has_images || q.points != 1.0 || !q.explanation.is_empty() || q.time_limit_s.is_some() {
            sink.warn(at, "pictures, points, explanation and time are not kept in Aiken");
        }
        out.push_str(&one_line(&q.prompt));
        out.push('\n');
        for (letter, option) in ('A'..).zip(&options) {
            out.push_str(&format!("{letter}. {option}\n"));
        }
        out.push_str(&format!("ANSWER: {}\n\n", ('A'..).nth(answer).unwrap_or('A')));
    }
    out.into_bytes()
}
