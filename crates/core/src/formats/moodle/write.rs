//! Moodle XML export, with pictures embedded.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use crate::formats::html::escape;
use crate::formats::sink;
use crate::formats::sink::{OPEN_TEXT_CHARS, Sink};
use crate::image;
use crate::model::*;

struct Writer<'a> {
    load_image: &'a dyn Fn(&str) -> Option<Vec<u8>>,
    sink: &'a mut Sink,
    at: u32,
}

impl Writer<'_> {
    /// `<tag format="html"><text>…</text><file/></tag>`, with extra XML inside.
    fn block(
        &mut self,
        tag: &str,
        attributes: &str,
        text: &str,
        image: Option<&ImageRef>,
        extra: &str,
    ) -> String {
        let mut content = format!("<p>{}</p>", escape(text).replace('\n', "<br>"));
        let mut file = String::new();
        if let Some(image) = image {
            let found =
                (self.load_image)(&image.id).and_then(|bytes| Some((image::probe(&bytes)?.extension, bytes)));
            match found {
                Some((extension, bytes)) => {
                    let name = format!("{}.{extension}", sink::new_id());
                    content.push_str(&format!(
                        "<p><img src=\"@@PLUGINFILE@@/{name}\" alt=\"{}\"></p>",
                        escape(&image.alt)
                    ));
                    file = format!(
                        "<file name=\"{name}\" path=\"/\" encoding=\"base64\">{}</file>",
                        STANDARD.encode(bytes)
                    );
                }
                None => self.sink.warn(self.at, "image not included: the picture could not be loaded"),
            }
        }
        format!("<{tag}{attributes} format=\"html\"><text>{}</text>{file}{extra}</{tag}>\n", escape(&content))
    }

    fn answer(&mut self, fraction: &str, choice: &Choice, extra: &str) -> String {
        let attributes = format!(" fraction=\"{fraction}\"");
        self.block("answer", &attributes, &choice.text, choice.image.as_ref(), extra)
    }

    /// The Moodle type and the type-specific elements.
    fn body(&mut self, kind: &QuestionKind) -> Option<(&'static str, String)> {
        use QuestionKind::*;
        let plain = |fraction: &str, text: &str, extra: &str| {
            format!("<answer fraction=\"{fraction}\"><text>{}</text>{extra}</answer>\n", escape(text))
        };
        Some(match kind {
            SingleChoice { options, correct } => {
                let answers: String = options
                    .iter()
                    .map(|o| self.answer(if &o.id == correct { "100" } else { "0" }, o, ""))
                    .collect();
                (
                    "multichoice",
                    format!("<single>true</single><shuffleanswers>true</shuffleanswers>\n{answers}"),
                )
            }
            MultipleChoice { options, correct, partial_credit } => {
                let share = format!("{:.5}", 100.0 / correct.len().max(1) as f64);
                let wrong = if *partial_credit { "0" } else { "-100" };
                let answers: String = options
                    .iter()
                    .map(|o| self.answer(if correct.contains(&o.id) { &share } else { wrong }, o, ""))
                    .collect();
                (
                    "multichoice",
                    format!("<single>false</single><shuffleanswers>true</shuffleanswers>\n{answers}"),
                )
            }
            TrueFalse { correct } => {
                let (yes, no) = if *correct { ("100", "0") } else { ("0", "100") };
                ("truefalse", plain(yes, "true", "") + &plain(no, "false", ""))
            }
            ShortAnswer { accepted, case_sensitive, accent_sensitive } => {
                if *accent_sensitive {
                    self.sink.warn(self.at, "Moodle has no setting for accent sensitive answers");
                }
                let answers: String = accepted.iter().map(|a| plain("100", a, "")).collect();
                ("shortanswer", format!("<usecase>{}</usecase>\n{answers}", u8::from(*case_sensitive)))
            }
            Numeric { value, tolerance, unit } => {
                let mut body =
                    plain("100", &value.to_string(), &format!("<tolerance>{tolerance}</tolerance>"));
                if !unit.is_empty() {
                    body.push_str(&format!(
                        "<units><unit><multiplier>1</multiplier><unit_name>{}</unit_name></unit></units>\n",
                        escape(unit)
                    ));
                }
                ("numerical", body)
            }
            Matching { pairs, partial_credit } => {
                if !partial_credit {
                    self.sink.warn(self.at, "Moodle always gives partial credit for matching");
                }
                let subs: String = pairs
                    .iter()
                    .map(|p| {
                        let right = format!("<answer><text>{}</text></answer>", escape(&p.right.text));
                        if p.right.image.is_some() {
                            self.sink.warn(self.at, "Moodle cannot show pictures on the right-hand side");
                        }
                        self.block("subquestion", "", &p.left.text, p.left.image.as_ref(), &right)
                    })
                    .collect();
                ("matching", format!("<shuffleanswers>true</shuffleanswers>\n{subs}"))
            }
            Ordering { items, partial_credit } => {
                let grading = if *partial_credit { "ABSOLUTE_POSITION" } else { "ALL_OR_NOTHING" };
                let answers: String = items
                    .iter()
                    .zip(1u32..)
                    .map(|(item, position)| self.answer(&position.to_string(), item, ""))
                    .collect();
                ("ordering", format!("<gradingtype>{grading}</gradingtype>\n{answers}"))
            }
            OpenText { max_chars, guidance } => {
                if *max_chars != OPEN_TEXT_CHARS {
                    self.sink.warn(self.at, "the character limit is not kept in Moodle XML");
                }
                let info = self.block("graderinfo", "", guidance, None, "");
                ("essay", format!("<responseformat>editor</responseformat>\n{info}"))
            }
            Poll { .. } => return None,
        })
    }
}

pub(in crate::formats) fn write(
    quiz: &Quiz,
    load_image: &dyn Fn(&str) -> Option<Vec<u8>>,
    sink: &mut Sink,
) -> Vec<u8> {
    let mut writer = Writer { load_image, sink, at: 0 };
    let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<quiz>\n");
    for (at, question) in (1..).zip(&quiz.questions) {
        writer.at = at;
        let Some((moodle_type, body)) = writer.body(&question.kind) else {
            writer.sink.warn(at, "question left out: Moodle XML has no polls");
            continue;
        };
        if question.time_limit_s.is_some() {
            writer.sink.warn(at, "the time limit is not kept in Moodle XML");
        }
        let text = writer.block("questiontext", "", &question.prompt, question.image.as_ref(), "");
        let feedback = writer.block("generalfeedback", "", &question.explanation, None, "");
        let tags: String =
            question.tags.iter().map(|t| format!("<tag><text>{}</text></tag>", escape(t))).collect();
        let tags = if tags.is_empty() { tags } else { format!("<tags>{tags}</tags>\n") };
        out.push_str(&format!(
            "<question type=\"{moodle_type}\">\n<name><text>Question {at}</text></name>\n{text}{feedback}\
             <defaultgrade>{}</defaultgrade>\n{body}{tags}</question>\n",
            question.points
        ));
    }
    out.push_str("</quiz>\n");
    out.into_bytes()
}
