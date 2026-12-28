mod common;

use std::collections::BTreeMap;

use airquiz_core::protocol::{SessionReport, SheetCell, SheetRow};
use airquiz_core::report::{self, ReportFormat};
use airquiz_core::*;
use common::*;

fn single(id: &str) -> Question {
    question(
        id,
        "Capital of Algeria?",
        QuestionKind::SingleChoice { options: choices(&["Algiers", "Oran", "Annaba"]), correct: "c0".into() },
    )
}

fn session(pass_percent: Option<u32>) -> Session {
    Session {
        id: "s".into(),
        quiz_id: None,
        title: "Test <1>".into(),
        code: "123456".into(),
        status: SessionStatus::Ended,
        settings: SessionSettings {
            pass_percent,
            join_fields: vec![JoinField {
                id: "class".into(),
                label: "Class".into(),
                required: false,
                choices: vec![],
            }],
            ..SessionSettings::default()
        },
        question_count: 1,
        // 2026-03-01 23:30 UTC.
        created_at: 1_772_407_800_000,
        started_at: None,
        ends_at: None,
        ended_at: None,
        paused_remaining_ms: None,
        released: false,
        live: None,
    }
}

fn grade(verdict: Verdict, points: f64) -> Grade {
    Grade { verdict, points, max_points: 1.0 }
}

/// A participant who answered question `q` with `option`, or left it blank.
fn taker(id: &str, name: &str, option: Option<&str>) -> (SheetRow, Option<Response>) {
    let right = option == Some("c0");
    let verdict = match option {
        Some(_) if right => Verdict::Correct,
        Some(_) => Verdict::Incorrect,
        None => Verdict::Blank,
    };
    let row = SheetRow {
        participant: Participant {
            id: id.into(),
            name: name.into(),
            fields: BTreeMap::from([("class".to_string(), "3B".to_string())]),
            status: ParticipantStatus::Submitted,
            online: false,
            assigned: 1,
            answered: u32::from(option.is_some()),
            points: f64::from(u8::from(right)),
            max_points: 1.0,
            pending: 0,
            extra_minutes: 0,
            focus_losses: 2,
            away_ms: 0,
            joined_at: 1_772_407_800_000,
            submitted_at: Some(1_772_407_900_000),
        },
        cells: vec![SheetCell { question_id: "q".into(), verdict }],
    };
    let response = option.map(|option| Response {
        participant_id: id.into(),
        question_id: "q".into(),
        answer: Answer::Choice { id: option.into() },
        grade: grade(verdict, row.participant.points),
        manual: false,
        comment: String::new(),
        answered_at: 1_772_407_850_000,
    });
    (row, response)
}

fn build(takers: Vec<(SheetRow, Option<Response>)>, pass: Option<u32>) -> SessionReport {
    let (rows, responses): (Vec<_>, Vec<_>) = takers.into_iter().unzip();
    let responses = responses.into_iter().flatten().collect();
    report::build(session(pass), "Lycée".into(), &[single("q")], rows, responses)
}

/// `right` correct answers first, the rest wrong.
fn class(total: usize, right: usize) -> Vec<(SheetRow, Option<Response>)> {
    (0..total)
        .map(|i| {
            taker(&format!("p{i:02}"), &format!("Name {i:02}"), Some(if i < right { "c0" } else { "c1" }))
        })
        .collect()
}

#[test]
fn summary_and_question_statistics() {
    let report = build(class(4, 3), Some(50));
    let s = &report.summary;
    assert_eq!((s.participants, s.submitted, s.passed), (4, 4, Some(3)));
    assert_eq!((s.mean_percent, s.median_percent), (Some(75.0), Some(100.0)));
    assert_eq!((s.min_percent, s.max_percent), (Some(0.0), Some(100.0)));
    assert!((s.std_dev.unwrap() - 43.301).abs() < 0.001);
    assert_eq!(s.histogram, [1, 0, 0, 0, 0, 0, 0, 0, 0, 3]);
    let q = &report.questions[0];
    assert_eq!((q.assigned, q.answered, q.facility), (4, 4, Some(0.75)));
    assert_eq!(q.discrimination, None, "too few for a meaningful figure");
    let counts: Vec<_> = q.distribution.iter().map(|a| (a.label.as_str(), a.count, a.correct)).collect();
    assert_eq!(counts, [("Algiers", 3, true), ("Oran", 1, false), ("Annaba", 0, false)]);
}

#[test]
fn discrimination_compares_the_top_and_bottom_of_the_class() {
    let report = build(class(10, 5), None);
    assert_eq!(report.questions[0].discrimination, Some(1.0));
    assert_eq!(report.summary.passed, None);
}

#[test]
fn blanks_count_as_zero_and_removed_people_not_at_all() {
    let mut takers = class(2, 2);
    takers.push(taker("blank", "Blank", None));
    let mut removed = taker("out", "Troll", Some("c1"));
    removed.0.participant.status = ParticipantStatus::Removed;
    takers.push(removed);
    let report = build(takers, None);
    assert_eq!(report.summary.participants, 3);
    assert_eq!(report.rows.len(), 4);
    let q = &report.questions[0];
    assert_eq!((q.assigned, q.answered), (3, 2));
    assert!((q.facility.unwrap() - 2.0 / 3.0).abs() < 1e-9);
}

#[test]
fn an_empty_session_and_a_zero_maximum_have_no_percentages() {
    let empty = build(Vec::new(), Some(50));
    assert_eq!(empty.summary.mean_percent, None);
    assert_eq!(empty.summary.histogram, [0; 10]);
    assert_eq!(empty.questions[0].facility, None);
    let mut zero = taker("a", "A", None);
    zero.0.participant.max_points = 0.0;
    let report = build(vec![zero], Some(50));
    assert_eq!((report.summary.mean_percent, report.summary.passed), (None, Some(0)));
    for format in [ReportFormat::Csv, ReportFormat::Xlsx, ReportFormat::Html] {
        assert!(!report::export(&empty, format, 0).bytes.is_empty());
    }
}

#[test]
fn typed_answers_are_grouped_like_they_are_marked() {
    let q = question(
        "q",
        "Capital?",
        QuestionKind::ShortAnswer {
            accepted: vec!["Alger".into()],
            case_sensitive: false,
            accent_sensitive: false,
        },
    );
    let mut answers: Vec<Answer> = ["Alger", " alger ", "ALGÉR", "Oran", "  "]
        .iter()
        .map(|v| Answer::Text { value: (*v).into() })
        .collect();
    answers.extend((0..25).map(|i| Answer::Text { value: format!("guess {i:02}") }));
    answers.push(Answer::Bool { value: true });
    let refs: Vec<&Answer> = answers.iter().collect();
    let groups = report::distribution(&q, &refs);
    assert_eq!((groups[0].label.as_str(), groups[0].count, groups[0].correct), ("Alger", 3, true));
    assert_eq!(groups.len(), 21);
    assert_eq!(groups[20].label, "Other answers");
    assert_eq!(groups.iter().map(|g| g.count).sum::<u32>(), 29);
}

#[test]
fn numbers_orderings_and_pairs() {
    let numeric = &every_kind()[4];
    let answers = [2.25, 2.259, 3.2, 3.2].map(|value| Answer::Number { value });
    let groups = report::distribution(numeric, &answers.iter().collect::<Vec<_>>());
    let counts: Vec<_> = groups.iter().map(|g| (g.key.as_str(), g.count, g.correct)).collect();
    assert_eq!(counts, [("3.2", 2, false), ("2.25", 1, true), ("2.259", 1, true)]);

    let ordering = &every_kind()[5];
    let order = |ids: &[&str]| Answer::Order { ids: ids.iter().map(|i| i.to_string()).collect() };
    let answers = [order(&["c0", "c1"]), order(&["c1", "c0"]), order(&["c0"])];
    let groups = report::distribution(ordering, &answers.iter().collect::<Vec<_>>());
    assert_eq!((groups[0].count, groups[1].count), (1, 2));

    let matching = &every_kind()[6];
    let pairs = |p: &[(&str, &str)]| Answer::Pairs {
        pairs: p.iter().map(|(l, r)| (l.to_string(), r.to_string())).collect(),
    };
    let answers = [pairs(&[("France", "Paris"), ("Egypt", "Cairo")]), pairs(&[("France", "Cairo")])];
    let groups = report::distribution(matching, &answers.iter().collect::<Vec<_>>());
    assert_eq!((groups[0].count, groups[1].count), (1, 1));

    assert!(report::distribution(&every_kind()[7], &[]).is_empty());
}

fn hostile() -> SessionReport {
    let mut takers = class(1, 1);
    takers.push(taker("x", "=cmd|'/c calc'!A1", Some("c1")));
    takers.push(taker("y", "<script>alert(1)</script>", Some("c1")));
    build(takers, Some(50))
}

#[test]
fn csv_report() {
    let file = report::export(&hostile(), ReportFormat::Csv, 60);
    assert_eq!(file.filename, "Test-1-results.csv");
    let text = String::from_utf8(file.bytes).unwrap();
    assert!(text.starts_with("\u{feff}Name,Class,Status,Points,Max points,Percent,Passed"));
    assert!(text.contains("'=cmd|"));
    // One hour east of UTC moves the join time to the next day.
    assert!(text.contains("2026-03-02 00:30"), "{text}");
    assert!(text.contains("Name 00,3B,Submitted,1,1,100,Yes,1,2,"));
}

#[test]
fn html_report_is_escaped_and_self_contained() {
    let file = report::export(&hostile(), ReportFormat::Html, 0);
    let html = String::from_utf8(file.bytes).unwrap();
    assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
    assert!(!html.contains("<script"));
    assert!(html.contains("Test &lt;1&gt;") && html.contains("Lycée") && html.contains("@page"));
    for external in ["http://", "https://", "url(", "src="] {
        assert!(!html.contains(external), "{external}");
    }
}

#[test]
fn xlsx_report_holds_numbers_and_text() {
    let file = report::export(&hostile(), ReportFormat::Xlsx, 0);
    use calamine::{Data, Reader};
    let mut book: calamine::Xlsx<_> = calamine::Xlsx::new(std::io::Cursor::new(file.bytes)).unwrap();
    assert_eq!(book.sheet_names(), ["Results", "Questions", "Answers"]);
    let results = book.worksheet_range("Results").unwrap();
    assert_eq!(results.get_value((0, 0)), Some(&Data::String("Name".into())));
    let row = results.rows().find(|r| r[0] == Data::String("Name 00".into())).unwrap();
    assert_eq!((&row[3], &row[5]), (&Data::Float(1.0), &Data::Float(1.0)));
    let names: Vec<String> = results.rows().map(|r| r[0].to_string()).collect();
    assert!(names.iter().any(|n| n == "=cmd|'/c calc'!A1"), "kept as text, not a formula");
    let answers = book.worksheet_range("Answers").unwrap();
    assert_eq!(answers.height(), 4);
}

#[test]
fn reports_are_deterministic() {
    for format in [ReportFormat::Csv, ReportFormat::Xlsx, ReportFormat::Html] {
        let report = hostile();
        assert_eq!(report::export(&report, format, 0).bytes, report::export(&report, format, 0).bytes);
    }
}
