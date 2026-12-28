mod common;

use airquiz_core::Choice;
use airquiz_core::QuestionKind::*;
use common::*;

fn text_of<'a>(options: &'a [Choice], id: &str) -> &'a str {
    options.iter().find(|o| o.id == id).map_or("?", |o| &o.text)
}

#[test]
fn v1_exam_file() {
    let imported = import("v1-sample-quiz.json", &fixture("v1-sample-quiz.json"));
    assert_eq!(imported.format, "json");
    assert!(imported.warnings.is_empty());
    let quiz = &imported.quizzes[0];
    assert_eq!((quiz.title.as_str(), quiz.questions.len()), ("Sample Quiz", 6));
    assert_eq!(quiz.questions[0].time_limit_s, Some(30));
    let SingleChoice { options, correct } = &quiz.questions[4].kind else { panic!() };
    assert_eq!(text_of(options, correct), "الجزائر");
}

#[test]
fn v1_correct_index_data_url_and_bad_questions() {
    let file = r#"{"title":"t","questions":[
        {"id":1,"text":"a","options":["x","y"],"correct_index":1,"image":
         "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGNgAAAAAAUAAQ0KLbQAAAAASUVORK5CYII="},
        {"id":2,"text":"b","options":["x","y"],"correct":"z"},
        {"id":3,"text":"c","options":["x","y"],"correct":"x","image":"https://example.org/a.png"},
        {"id":4,"options":["x","y"],"correct":"x"}
    ]}"#;
    let imported = import_text("old.json", file);
    let q = questions(&imported);
    assert_eq!(q.len(), 2);
    let SingleChoice { options, correct } = &q[0].kind else { panic!() };
    assert_eq!(text_of(options, correct), "y");
    let image = q[0].image.as_ref().unwrap();
    assert_eq!((image.id.as_str(), image.width, image.height), ("media-1", 1, 1));
    assert_eq!(imported.media.len(), 1);
    assert!(q[1].image.is_none());
    let numbers: Vec<_> = imported.warnings.iter().map(|w| w.at).collect();
    assert_eq!(numbers, [Some(2), Some(3), Some(4)]);
}

#[test]
fn json_ids_are_replaced_and_references_follow() {
    let file = r#"{"airquiz":2,"quiz":{"id":"x","title":"T","questions":[
        {"id":"q","prompt":"p","points":2,"type":"single_choice",
         "options":[{"id":"right","text":"A"},{"id":"wrong","text":"B"}],"correct":"right"},
        {"id":"q","prompt":"dangling","points":1,"type":"single_choice",
         "options":[{"id":"a","text":"A"},{"id":"b","text":"B"}],"correct":"zzz"},
        {"id":"q","prompt":"nonsense","type":"riddle"}
    ]}}"#;
    let imported = import_text("q.json", file);
    let q = questions(&imported);
    assert_eq!(q.len(), 1);
    assert_eq!(imported.warnings.len(), 2);
    let SingleChoice { options, correct } = &q[0].kind else { panic!() };
    assert_ne!(options[0].id, "right");
    assert_eq!(&options[0].id, correct);
}

#[test]
fn csv_with_every_type() {
    let imported = import("sample-quiz.csv", &fixture("sample-quiz.csv"));
    assert_eq!(imported.format, "csv");
    assert!(imported.warnings.is_empty(), "{:?}", imported.warnings);
    let q = questions(&imported);
    assert_eq!(q.len(), 9);
    assert_eq!(q[0].tags, ["geography"]);
    let MultipleChoice { options, correct, .. } = &q[1].kind else { panic!() };
    assert_eq!(correct.iter().map(|id| text_of(options, id)).collect::<Vec<_>>(), ["2", "7"]);
    assert!(matches!(&q[4].kind, Numeric { value, tolerance, .. } if *value == 2.25 && *tolerance == 0.01));
    assert!(matches!(&q[6].kind, Matching { pairs, .. } if pairs[1].right.text == "Madrid"));
    assert!(matches!(&q[8].kind, Poll { multiple: true, .. }));
    assert_eq!(q[8].points, 0.0);
}

#[test]
fn french_semicolon_csv_in_utf8_and_windows_1252() {
    let utf8 = String::from_utf8(fixture("sample-quiz-fr.csv")).unwrap();
    let (latin, _, _) = encoding_rs::WINDOWS_1252.encode(&utf8);
    for bytes in [utf8.as_bytes(), &latin] {
        let imported = import("fr.csv", bytes);
        assert!(imported.warnings.is_empty(), "{:?}", imported.warnings);
        let q = questions(&imported);
        assert_eq!(q.len(), 3);
        assert_eq!(q[0].points, 1.5);
        assert!(matches!(q[1].kind, TrueFalse { correct: true }));
        assert_eq!(q[1].prompt, "L'Algérie est en Afrique.");
        let SingleChoice { options, correct } = &q[2].kind else { panic!() };
        assert_eq!(text_of(options, correct), "56");
    }
}

#[test]
fn arabic_headers_tabs_and_legacy_encodings() {
    let text = "السؤال\tالخيار1\tالخيار2\tالإجابة الصحيحة\nما هي عاصمة الجزائر؟\tوهران\tالجزائر\tالجزائر\n";
    let (arabic, _, _) = encoding_rs::WINDOWS_1256.encode(text);
    let utf16: Vec<u8> =
        [0xFF, 0xFE].into_iter().chain(text.encode_utf16().flat_map(u16::to_le_bytes)).collect();
    let bom = format!("\u{feff}{text}");
    for bytes in [text.as_bytes(), bom.as_bytes(), &arabic, &utf16] {
        let imported = import("arabic.tsv", bytes);
        let SingleChoice { options, correct } = &questions(&imported)[0].kind else { panic!() };
        assert_eq!(text_of(options, correct), "الجزائر");
    }
}

#[test]
fn csv_bad_rows_become_warnings() {
    let text = "question,option1,option2,correct,points,type\n\
                Good,a,b,A,1,\n\
                No answer,a,b,,1,\n\
                One option,a,,A,1,\n\
                Unknown,a,b,A,1,riddle\n\
                Bad points,a,b,2,lots,\n\
                By text,\"yes, really\",no,\"yes, really\",1,\n";
    let imported = import_text("x.csv", text);
    assert_eq!(questions(&imported).len(), 3);
    let numbers: Vec<_> = imported.warnings.iter().filter_map(|w| w.at).collect();
    assert_eq!(numbers, [2, 3, 4, 5]);
}

#[test]
fn xlsx_first_sheet_with_a_stray_cell_far_away() {
    let mut book = rust_xlsxwriter::Workbook::new();
    let sheet = book.add_worksheet();
    for (column, text) in (0..).zip(["question", "option1", "option2", "correct", "points"]) {
        sheet.write_string(0, column, text).unwrap();
    }
    sheet.write_string(1, 0, "Two plus two?").unwrap();
    for (column, number) in (1..).zip([3.0, 4.0, 2.0, 2.5]) {
        sheet.write_number(1, column, number).unwrap();
    }
    // A grid-based reader would allocate billions of cells for this.
    sheet.write_string(1_048_575, 16_383, "stray").unwrap();
    let imported = import("sheet.xlsx", &book.save_to_buffer().unwrap());
    assert_eq!(imported.format, "xlsx");
    let q = questions(&imported);
    assert_eq!((q.len(), q[0].points), (1, 2.5));
    let SingleChoice { options, correct } = &q[0].kind else { panic!() };
    assert_eq!(text_of(options, correct), "4");
}

#[test]
fn gift_file() {
    let imported = import("Sample.gift", &fixture("sample-quiz.gift"));
    assert_eq!(imported.format, "gift");
    assert!(imported.warnings.is_empty(), "{:?}", imported.warnings);
    let q = questions(&imported);
    assert_eq!(q.len(), 11);
    assert_eq!(q[0].explanation, "Algiers is the capital.");
    assert_eq!(q[0].tags, ["Geography"]);
    assert!(
        matches!(&q[1].kind, MultipleChoice { correct, partial_credit: false, .. } if correct.len() == 2)
    );
    assert!(matches!(q[2].kind, TrueFalse { correct: true }));
    assert!(matches!(&q[3].kind, ShortAnswer { accepted, .. } if accepted.len() == 2));
    assert!(matches!(q[4].kind, Numeric { value, .. } if value == 1789.0));
    assert!(matches!(q[5].kind, Numeric { value, tolerance, .. } if value == 3.0 && tolerance == 2.0));
    assert!(matches!(&q[6].kind, Matching { pairs, .. } if pairs.len() == 2));
    assert!(matches!(q[7].kind, OpenText { .. }));
    assert_eq!(q[8].prompt, "In the equation x = 2, what is x: a {set} or a number?");
    assert!(matches!(&q[8].kind, SingleChoice { options, .. } if options[1].text == "a {set}"));
    assert_eq!(q[9].prompt, "Mahatma Gandhi's birthday is _____ each year.");
    assert_eq!(q[10].prompt, "Which tag starts a paragraph?");
}

#[test]
fn gift_detected_in_a_txt_file_and_bad_blocks_warn() {
    let text = "Fine? {T}\n\nNo braces here\n\nAlso fine {F}\n\nUnclosed {=a ~b\n";
    let imported = import_text("questions.txt", text);
    assert_eq!(imported.format, "gift");
    assert_eq!(questions(&imported).len(), 2);
    let numbers: Vec<_> = imported.warnings.iter().map(|w| w.at).collect();
    assert_eq!(numbers, [Some(2), Some(4)]);
}

#[test]
fn aiken_file_and_missing_answers() {
    let imported = import("quiz.txt", &fixture("sample-quiz.aiken.txt"));
    assert_eq!(imported.format, "aiken");
    assert_eq!(questions(&imported).len(), 3);
    let broken = "First?\nA. a\nB. b\nSecond?\nA. a\nB. b\nANSWER: B\nThird?\nA. a\nB. b\nANSWER: D\n";
    let imported = import_text("quiz.txt", broken);
    assert_eq!(questions(&imported).len(), 1);
    assert_eq!(questions(&imported)[0].prompt, "Second?");
    assert_eq!(imported.warnings.len(), 2);
}

#[test]
fn moodle_file_with_a_picture() {
    let imported = import("bank.xml", &fixture("sample-moodle.xml"));
    assert_eq!(imported.format, "moodle");
    let q = questions(&imported);
    assert_eq!(q.len(), 8);
    assert_eq!((q[0].prompt.as_str(), q[0].points), ("Which planet is shown?", 2.0));
    assert_eq!(q[0].image.as_ref().map(|i| i.alt.as_str()), Some("A red planet"));
    assert_eq!(q[0].explanation, "Mars is red & dusty.");
    assert_eq!(q[0].tags, ["Science"]);
    assert_eq!(imported.media.len(), 1);
    assert!(matches!(&q[1].kind, MultipleChoice { partial_credit: true, correct, .. } if correct.len() == 2));
    assert_eq!(q[2].prompt, "2 < 3");
    assert!(matches!(&q[3].kind, ShortAnswer { case_sensitive: true, .. }));
    assert!(matches!(q[4].kind, Numeric { tolerance, .. } if tolerance == 10.0));
    assert!(matches!(&q[5].kind, Matching { pairs, .. } if pairs.len() == 2));
    assert!(matches!(&q[6].kind, OpenText { guidance, .. } if guidance == "Look for a control."));
    assert!(matches!(&q[7].kind, Ordering { items, .. } if items[0].text == "Observe"));
    // The distractor and the cloze question.
    assert_eq!(imported.warnings.len(), 2);
}
