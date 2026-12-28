//! Splits a GIFT file into questions.

use super::{SPECIAL, answers};
use crate::formats::sink::{self, Sink};
use crate::formats::{FormatError, html};
use crate::model::Quiz;

/// Stand-ins for escaped characters while the syntax is read.
const HIDDEN: u32 = 0xE000;
const NEWLINE: char = '\u{e00f}';

/// Replaces `\x` escapes with private-use characters.
fn hide(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().filter(|c| !('\u{e000}'..='\u{e00f}').contains(c)).peekable();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        let escaped = chars.peek().copied();
        let stand_in = match escaped {
            Some('n') => Some(NEWLINE),
            Some('\\') => char::from_u32(HIDDEN + SPECIAL.len() as u32),
            Some(c) => SPECIAL.iter().position(|&s| s == c).and_then(|i| char::from_u32(HIDDEN + i as u32)),
            None => None,
        };
        match stand_in {
            Some(stand_in) => {
                out.push(stand_in);
                chars.next();
            }
            None => out.push('\\'),
        }
    }
    out
}

pub(super) fn restore(text: &str) -> String {
    text.chars()
        .map(|c| match u32::from(c).checked_sub(HIDDEN).map(|i| i as usize) {
            Some(i) if i < SPECIAL.len() => SPECIAL[i],
            Some(i) if i == SPECIAL.len() => '\\',
            _ if c == NEWLINE => '\n',
            _ => c,
        })
        .collect()
}

/// Questions are separated by blank lines that are not inside braces.
fn blocks(text: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut current = String::new();
    let mut depth = 0i32;
    for line in text.lines().filter(|l| !l.trim_start().starts_with("//")) {
        if line.trim().is_empty() && depth <= 0 {
            if !current.is_empty() {
                blocks.push(std::mem::take(&mut current));
            }
            depth = 0;
            continue;
        }
        if line.trim_start().starts_with("$CATEGORY:") && depth <= 0 {
            if !current.is_empty() {
                blocks.push(std::mem::take(&mut current));
            }
            blocks.push(line.trim().to_string());
            continue;
        }
        depth += line.matches('{').count() as i32 - line.matches('}').count() as i32;
        current.push_str(line);
        current.push('\n');
    }
    if !current.is_empty() {
        blocks.push(current);
    }
    blocks
}

/// The last part of a category path is the useful name.
fn category(block: &str) -> Option<String> {
    let path = block.strip_prefix("$CATEGORY:")?;
    let name = path.rsplit('/').map(str::trim).find(|p| !p.is_empty())?;
    Some(if matches!(name, "top" | "$course$") { String::new() } else { restore(name) })
}

/// The leading `[html]`, `[plain]`, `[markdown]` or `[moodle]` marker.
fn strip_format(text: &str) -> (bool, &str) {
    let text = text.trim();
    for marker in ["[html]", "[plain]", "[markdown]", "[moodle]"] {
        if let Some(rest) = text.strip_prefix(marker) {
            return (marker == "[html]", rest.trim_start());
        }
    }
    (false, text)
}

fn plain(text: &str, is_html: bool) -> String {
    let text = restore(text.trim());
    if is_html || text.starts_with("<p") { html::to_text(&text).0 } else { text }
}

fn question(block: &str) -> Result<(crate::model::Question, Option<&'static str>), &'static str> {
    let mut rest = block.trim();
    if let Some((_, after)) = rest.strip_prefix("::").and_then(|r| r.split_once("::")) {
        rest = after.trim_start();
    }
    let (is_html, rest) = strip_format(rest);
    let (before, rest) = rest.split_once('{').ok_or("there is no { } with the answers")?;
    let (body, after) = rest.split_once('}').ok_or("the { } is not closed")?;
    let (body, general) = body.split_once("####").unwrap_or((body, ""));
    let mut prompt = plain(before, is_html);
    if !after.trim().is_empty() {
        // "Missing word" style: the answer goes where the braces were.
        prompt = format!("{prompt} _____ {}", plain(after, is_html));
    }
    let answer = answers::read(body)?;
    let mut question = sink::question(prompt, answer.kind);
    question.explanation = match plain(general, is_html) {
        general if general.is_empty() => answer.feedback,
        general => general,
    };
    Ok((question, answer.note))
}

pub(in crate::formats) fn read(text: &str, title: &str, sink: &mut Sink) -> Result<Quiz, FormatError> {
    let mut questions = Vec::new();
    let mut tag = String::new();
    let mut number = 0;
    for block in blocks(&hide(text)) {
        if let Some(name) = category(&block) {
            tag = name;
            continue;
        }
        number += 1;
        match question(&block) {
            Ok((mut question, note)) => {
                if let Some(note) = note {
                    sink.warn(number, note);
                }
                question.tags.extend((!tag.is_empty()).then(|| tag.clone()));
                sink.push(&mut questions, number, question);
            }
            Err(why) => sink.warn(number, format!("question left out: {why}")),
        }
    }
    Ok(sink::quiz(title, questions))
}
