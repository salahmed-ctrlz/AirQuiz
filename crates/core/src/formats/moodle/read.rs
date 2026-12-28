//! Moodle XML import.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use super::tree::{self, Element};
use crate::formats::sink::{self, OPEN_TEXT_CHARS, Sink};
use crate::formats::{FormatError, html};
use crate::model::*;

struct Rich {
    text: String,
    image: Option<ImageRef>,
}

/// A Moodle `<x format="html"><text/><file/></x>` block as plain text plus its
/// first picture.
fn rich(node: Option<&Element>, at: u32, sink: &mut Sink) -> Rich {
    let Some(node) = node else { return Rich { text: String::new(), image: None } };
    let raw = node.value("text");
    let plain_format = matches!(node.attribute("format"), Some("plain_text" | "markdown"));
    let (text, mut pictures) =
        if plain_format { (raw.to_string(), Vec::new()) } else { html::to_text(raw) };

    let files: Vec<&Element> = node.all("file").collect();
    // A file nothing refers to is still a picture the author attached.
    if pictures.is_empty() && !files.is_empty() {
        let src = format!("@@PLUGINFILE@@/{}", files[0].attribute("name").unwrap_or_default());
        pictures.push(html::Image { src, alt: String::new() });
    }
    if pictures.len() > 1 {
        sink.warn(at, "only the first picture of a text was kept");
    }
    let image = pictures.first().and_then(|picture| {
        let bytes = file_bytes(&picture.src, &files);
        if bytes.is_none() {
            sink.warn(at, "image left out: only pictures stored inside the file can be imported");
        }
        sink.add_image(at, bytes?, &picture.alt)
    });
    Rich { text, image }
}

fn file_bytes(src: &str, files: &[&Element]) -> Option<Vec<u8>> {
    let payload = if let Some(data) = src.strip_prefix("data:") {
        data.split_once(";base64,")?.1.to_string()
    } else {
        let path = src.strip_prefix("@@PLUGINFILE@@/")?.split('?').next()?;
        let name = percent_decode(path.rsplit('/').next()?);
        let file = files.iter().find(|f| f.attribute("name") == Some(name.as_str()))?;
        file.text.clone()
    };
    let compact: String = payload.chars().filter(|c| !c.is_ascii_whitespace()).collect();
    STANDARD.decode(compact).ok()
}

fn percent_decode(path: &str) -> String {
    let mut out = Vec::with_capacity(path.len());
    let mut bytes = path.bytes();
    while let Some(byte) = bytes.next() {
        if byte != b'%' {
            out.push(byte);
            continue;
        }
        let hex: Vec<u8> = bytes.by_ref().take(2).collect();
        match std::str::from_utf8(&hex).ok().and_then(|h| u8::from_str_radix(h, 16).ok()) {
            Some(decoded) => out.push(decoded),
            None => {
                out.push(b'%');
                out.extend(hex);
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

struct Answer {
    fraction: f64,
    content: Rich,
    tolerance: f64,
}

fn answers(question: &Element, at: u32, sink: &mut Sink) -> Vec<Answer> {
    let number = |text: &str| text.trim().parse::<f64>().ok().filter(|n| n.is_finite());
    question
        .all("answer")
        .map(|a| Answer {
            fraction: a.attribute("fraction").and_then(number).unwrap_or(0.0),
            // Answers put <text> directly inside, the same shape as other blocks.
            content: rich(Some(a), at, sink),
            tolerance: number(a.value("tolerance")).unwrap_or(0.0).abs(),
        })
        .collect()
}

fn as_choice(answer: &Answer) -> Choice {
    Choice { image: answer.content.image.clone(), ..sink::choice(answer.content.text.clone()) }
}

fn flag(question: &Element, name: &str) -> bool {
    matches!(question.value(name), "true" | "1")
}

fn choice_kind(question: &Element, answers: &[Answer]) -> QuestionKind {
    let options: Vec<Choice> = answers.iter().map(as_choice).collect();
    if flag(question, "single") {
        let best = answers
            .iter()
            .zip(&options)
            .filter(|(a, _)| a.fraction > 0.0)
            .reduce(|best, next| if next.0.fraction > best.0.fraction { next } else { best });
        let correct = best.map(|(_, o)| o.id.clone()).unwrap_or_default();
        return QuestionKind::SingleChoice { options, correct };
    }
    let correct = answers
        .iter()
        .zip(&options)
        .filter(|(a, _)| a.fraction > 0.0)
        .map(|(_, o)| o.id.clone())
        .collect();
    let all_or_nothing =
        answers.iter().filter(|a| a.fraction <= 0.0).all(|a| a.fraction <= -100.0);
    QuestionKind::MultipleChoice { options, correct, partial_credit: !all_or_nothing }
}

fn kind(
    question: &Element,
    moodle_type: &str,
    at: u32,
    sink: &mut Sink,
) -> Result<QuestionKind, String> {
    Ok(match moodle_type {
        "multichoice" => choice_kind(question, &answers(question, at, sink)),
        "truefalse" => {
            let right = answers(question, at, sink)
                .into_iter()
                .find(|a| a.fraction >= 100.0)
                .ok_or("neither true nor false is marked correct")?;
            QuestionKind::TrueFalse { correct: right.content.text.eq_ignore_ascii_case("true") }
        }
        "shortanswer" => {
            let all = answers(question, at, sink);
            let total = all.len();
            let accepted: Vec<String> =
                all.into_iter().filter(|a| a.fraction >= 100.0).map(|a| a.content.text).collect();
            if accepted.len() < total {
                sink.warn(at, "answers worth partial credit were left out");
            }
            QuestionKind::ShortAnswer {
                accepted,
                case_sensitive: flag(question, "usecase"),
                accent_sensitive: false,
            }
        }
        "numerical" => {
            let right = answers(question, at, sink)
                .into_iter()
                .find(|a| a.fraction >= 100.0)
                .ok_or("there is no full-credit number")?;
            let value = right.content.text.trim().parse().map_err(|_| "the number is not understood")?;
            let unit = question
                .child("units")
                .and_then(|u| u.child("unit"))
                .map_or("", |u| u.value("unit_name"));
            QuestionKind::Numeric { value, tolerance: right.tolerance, unit: unit.to_string() }
        }
        "matching" => {
            let mut pairs = Vec::new();
            for sub in question.all("subquestion") {
                let left = rich(Some(sub), at, sink);
                let right = rich(sub.child("answer"), at, sink);
                if left.text.is_empty() && left.image.is_none() {
                    sink.warn(at, "extra right-hand answers were left out");
                    continue;
                }
                pairs.push(MatchPair {
                    left: Choice { image: left.image, ..sink::choice(left.text) },
                    right: Choice { image: right.image, ..sink::choice(right.text) },
                });
            }
            QuestionKind::Matching { pairs, partial_credit: true }
        }
        "essay" => QuestionKind::OpenText {
            max_chars: OPEN_TEXT_CHARS,
            guidance: rich(question.child("graderinfo"), at, sink).text,
        },
        "ordering" => {
            // The fraction of an ordering answer is its position.
            let mut all = answers(question, at, sink);
            all.sort_by(|a, b| a.fraction.total_cmp(&b.fraction));
            QuestionKind::Ordering {
                items: all.iter().map(as_choice).collect(),
                partial_credit: question.value("gradingtype") != "ALL_OR_NOTHING",
            }
        }
        other => return Err(format!("\"{other}\" questions are not supported")),
    })
}

fn question(node: &Element, moodle_type: &str, at: u32, sink: &mut Sink) -> Result<Question, String> {
    let prompt = rich(node.child("questiontext"), at, sink);
    let mut question = sink::question(prompt.text, kind(node, moodle_type, at, sink)?);
    question.image = prompt.image;
    if let Ok(points) = node.value("defaultgrade").parse() {
        sink::set_points(&mut question, points);
    }
    question.explanation = rich(node.child("generalfeedback"), at, sink).text;
    question.tags = node
        .child("tags")
        .into_iter()
        .flat_map(|t| t.all("tag"))
        .map(|t| t.value("text").to_string())
        .filter(|t| !t.is_empty())
        .collect();
    Ok(question)
}

pub(in crate::formats) fn read(xml: &str, title: &str, sink: &mut Sink) -> Result<Quiz, FormatError> {
    let root = tree::parse(xml)?;
    let bank = root
        .child("quiz")
        .ok_or_else(|| FormatError::Malformed("this is not a Moodle question file".into()))?;
    let mut questions = Vec::new();
    let mut category = String::new();
    let mut number = 0;
    for node in bank.all("question") {
        let moodle_type = node.attribute("type").unwrap_or_default();
        if moodle_type == "category" {
            let path = node.child("category").map_or("", |c| c.value("text"));
            let name = path.rsplit('/').map(str::trim).find(|p| !p.is_empty()).unwrap_or_default();
            category = if matches!(name, "top" | "$course$") { String::new() } else { name.to_string() };
            continue;
        }
        number += 1;
        match question(node, moodle_type, number, sink) {
            Ok(mut question) => {
                if question.tags.is_empty() && !category.is_empty() {
                    question.tags.push(category.clone());
                }
                sink.push(&mut questions, number, question);
            }
            Err(why) => sink.warn(number, format!("question left out: {why}")),
        }
    }
    Ok(sink::quiz(title, questions))
}
