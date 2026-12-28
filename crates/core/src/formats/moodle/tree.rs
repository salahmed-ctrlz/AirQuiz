//! A small element tree. Moodle files are a few levels deep, so walking a tree
//! is clearer than tracking state across parser events.

use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};

use crate::formats::{FormatError, html};

const MAX_DEPTH: usize = 32;
const MAX_ELEMENTS: usize = 200_000;

#[derive(Default)]
pub(super) struct Element {
    pub name: String,
    pub attributes: Vec<(String, String)>,
    pub children: Vec<Element>,
    pub text: String,
}

impl Element {
    pub fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str())
    }

    pub fn child(&self, name: &str) -> Option<&Element> {
        self.children.iter().find(|c| c.name == name)
    }

    pub fn all<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Element> {
        self.children.iter().filter(move |c| c.name == name)
    }

    /// The trimmed text of a direct child, empty when absent.
    pub fn value(&self, name: &str) -> &str {
        self.child(name).map_or("", |c| c.text.trim())
    }
}

/// Custom entity declarations are never expanded, so there is no entity bomb.
pub(super) fn parse(xml: &str) -> Result<Element, FormatError> {
    let malformed = |m: &str| FormatError::Malformed(m.to_string());
    let mut reader = Reader::from_str(xml);
    let mut stack = vec![Element::default()];
    let mut elements = 0;
    loop {
        let event = reader.read_event().map_err(|e| malformed(&e.to_string()))?;
        match event {
            Event::Start(start) => {
                elements += 1;
                if stack.len() > MAX_DEPTH || elements > MAX_ELEMENTS {
                    return Err(FormatError::TooLarge);
                }
                stack.push(element(&start));
            }
            Event::Empty(start) => {
                elements += 1;
                if elements > MAX_ELEMENTS {
                    return Err(FormatError::TooLarge);
                }
                let child = element(&start);
                push(&mut stack, child);
            }
            Event::End(_) => {
                let done = stack.pop().filter(|_| !stack.is_empty());
                push(&mut stack, done.ok_or_else(|| malformed("unexpected closing tag"))?);
            }
            Event::Text(text) => append(&mut stack, &text),
            Event::CData(data) => append(&mut stack, &data),
            Event::GeneralRef(reference) => match html::entity(&reference) {
                Some(c) => append(&mut stack, c.encode_utf8(&mut [0; 4])),
                None => append(&mut stack, &format!("&{};", &*reference)),
            },
            Event::Eof => break,
            _ => {}
        }
    }
    match (stack.pop(), stack.is_empty()) {
        (Some(root), true) => Ok(root),
        _ => Err(malformed("the file ends early")),
    }
}

fn element(start: &BytesStart) -> Element {
    let attributes = start
        .attributes()
        .filter_map(Result::ok)
        .map(|a| (a.key.as_ref().to_string(), unescape(&a.value)))
        .collect();
    Element { name: start.name().as_ref().to_string(), attributes, ..Element::default() }
}

fn unescape(value: &str) -> String {
    quick_xml::escape::unescape(value).map_or_else(|_| value.to_string(), |v| v.into_owned())
}

fn push(stack: &mut [Element], child: Element) {
    if let Some(parent) = stack.last_mut() {
        parent.children.push(child);
    }
}

fn append(stack: &mut [Element], text: &str) {
    if let Some(current) = stack.last_mut() {
        current.text.push_str(text);
    }
}
