//! Input a student or a broken tool could produce.

mod common;

use std::io::{Cursor, Write};

use airquiz_core::formats::{self, FormatError};
use common::*;

fn zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes) in entries {
        writer.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
        writer.write_all(bytes).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

fn error(name: &str, bytes: &[u8]) -> FormatError {
    match formats::import(name, bytes) {
        Ok(imported) => panic!("{name} imported as {}", imported.format),
        Err(error) => error,
    }
}

#[test]
fn oversized_and_unknown_files() {
    assert!(matches!(error("big.csv", &vec![b'a'; 20 * 1024 * 1024 + 1]), FormatError::TooLarge));
    assert!(matches!(error("x.png", PNG), FormatError::Unknown));
    assert!(matches!(error("x.txt", b"just some notes"), FormatError::Unknown));
    assert!(matches!(error("x.zip", &zip(&[("a.txt", b"a")])), FormatError::Unknown));
    assert!(matches!(error("empty.json", b"  "), FormatError::Empty));
    assert!(matches!(error("x.json", b"{\"questions\": ["), FormatError::Malformed(_)));
    assert!(matches!(error("x.json", b"{\"airquiz\":3,\"quiz\":{}}"), FormatError::Malformed(_)));
    assert!(matches!(error("x.json", b"{\"questions\": []}"), FormatError::Empty));
}

#[test]
fn zip_bombs_are_refused() {
    let huge = vec![b' '; 11 * 1024 * 1024];
    assert!(matches!(error("bomb.airquiz", &zip(&[("quiz.json", &huge)])), FormatError::TooLarge));

    let filler = vec![0; 30 * 1024 * 1024];
    let entries: [(&str, &[u8]); 5] =
        [("xl/workbook.xml", b"<workbook/>"), ("a", &filler), ("b", &filler), ("c", &filler), ("d", &filler)];
    assert!(matches!(error("bomb.xlsx", &zip(&entries)), FormatError::TooLarge));
}

#[test]
fn picture_names_cannot_leave_the_media_folder() {
    let json = br#"{"airquiz":2,"quiz":{"id":"a","title":"t","questions":[{"id":"q","prompt":"p",
        "points":1,"type":"true_false","correct":true,
        "image":{"id":"../quiz.json","width":1,"height":1}}]}}"#;
    let imported = import("x.airquiz", &zip(&[("quiz.json", json)]));
    assert!(imported.quizzes[0].questions[0].image.is_none());
    assert!(imported.media.is_empty());
    assert_eq!(imported.warnings.len(), 1);
}

#[test]
fn entity_bombs_and_deep_xml_are_harmless() {
    let bomb = r#"<?xml version="1.0"?><!DOCTYPE quiz [<!ENTITY a "aaaaaaaaaa"><!ENTITY b "&a;&a;&a;">]>
        <quiz><question type="truefalse"><questiontext><text>&b;</text></questiontext>
        <answer fraction="100"><text>true</text></answer></question></quiz>"#;
    let imported = import_text("x.xml", bomb);
    assert_eq!(imported.quizzes[0].questions[0].prompt, "&b;");

    let deep = format!("<quiz>{}{}</quiz>", "<a>".repeat(10_000), "</a>".repeat(10_000));
    assert!(matches!(error("x.xml", deep.as_bytes()), FormatError::TooLarge));
    assert!(matches!(error("x.xml", b"<quiz><question>"), FormatError::Malformed(_)));
}

#[test]
fn markup_in_moodle_text_is_stripped() {
    let xml = r#"<quiz><question type="truefalse"><questiontext format="html"><text><![CDATA[
        <script>alert(1)</script><p onclick="x()">Is x < 3 &amp; y > 1?</p><STYLE>p{}</STYLE>
        ]]></text></questiontext><answer fraction="100"><text>true</text></answer></question></quiz>"#;
    let imported = import_text("x.xml", xml);
    assert_eq!(imported.quizzes[0].questions[0].prompt, "Is x < 3 & y > 1?");
}

#[test]
fn endless_files_are_cut_off() {
    let text = "question,correct\n".to_string() + &"q,true\n".repeat(2_500);
    let imported = import_text("x.csv", &text);
    assert_eq!(imported.quizzes[0].questions.len(), 2_000);
    assert_eq!(imported.warnings.len(), 1);
}

#[test]
fn truncated_and_random_input_never_panics() {
    for name in ["sample-quiz.csv", "sample-quiz.gift", "sample-quiz.aiken.txt", "sample-moodle.xml"] {
        let bytes = fixture(name);
        for end in (0..bytes.len()).step_by(7) {
            let _ = formats::import(name, &bytes[..end]);
            let _ = formats::import(name, &bytes[end..]);
        }
    }
    let scraps = [
        "::",
        "{",
        "}{",
        "::a::{=}",
        "x {#}",
        "x {%}",
        "x {=%5}",
        "<quiz",
        "[",
        "question,correct\n\"",
        "ANSWER: A",
        "x {#=}",
        "<quiz><question type=\"multichoice\"/></quiz>",
        "<a b='&#0;'>",
    ];
    for text in scraps {
        for name in ["a.gift", "a.xml", "a.csv", "a.txt", "a.json"] {
            let _ = formats::import(name, text.as_bytes());
        }
    }
}
