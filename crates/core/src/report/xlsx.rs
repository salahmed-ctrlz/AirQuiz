//! Three plain sheets: Results, Questions and Answers.

use rust_xlsxwriter::{
    DocProperties, ExcelDateTime, Format, FormatBorder, Workbook, Worksheet, XlsxError,
};

use super::{sheet, stats, time};
use crate::formats::table_guard;
use crate::model::*;
use crate::protocol::*;

/// Excel rejects longer cells.
const MAX_CELL_CHARS: usize = 32_000;

enum Value {
    Text(String),
    Number(f64),
    /// Held as a fraction and shown with a percent sign.
    Percent(f64),
    Date(Millis),
    Empty,
}

use Value::{Date, Empty, Number, Percent, Text};

fn count(n: u32) -> Value {
    Number(f64::from(n))
}

struct Styles {
    header: Format,
    percent: Format,
    date: Format,
    /// Shows formula-like text as typed and stops Excel running it on edit.
    quoted: Format,
}

impl Styles {
    fn new() -> Self {
        Self {
            header: Format::new()
                .set_bold()
                .set_background_color(0xF1F3F6)
                .set_border_bottom(FormatBorder::Thin)
                .set_border_bottom_color(0x8B93A3),
            percent: Format::new().set_num_format("0.0%"),
            date: Format::new().set_num_format("yyyy-mm-dd hh:mm"),
            quoted: Format::new().set_quote_prefix(),
        }
    }
}

struct Table {
    name: &'static str,
    /// Heading and width in characters.
    columns: Vec<(String, f64)>,
    rows: Vec<Vec<Value>>,
}

fn clip(text: &str) -> String {
    text.chars().take(MAX_CELL_CHARS).collect()
}

fn fill(out: &mut Worksheet, table: &Table, styles: &Styles, offset: i32) -> Result<(), XlsxError> {
    out.set_name(table.name)?;
    for (column, (heading, width)) in (0u16..).zip(&table.columns) {
        out.set_column_width(column, *width)?;
        out.write_string_with_format(0, column, clip(heading), &styles.header)?;
    }
    for (row, cells) in (1u32..).zip(&table.rows) {
        for (column, cell) in (0u16..).zip(cells) {
            match cell {
                Text(text) if table_guard(text) != *text => {
                    out.write_string_with_format(row, column, clip(text), &styles.quoted)?;
                }
                Text(text) => {
                    out.write_string(row, column, clip(text))?;
                }
                Number(n) => {
                    out.write_number(row, column, *n)?;
                }
                Percent(fraction) => {
                    out.write_number_with_format(row, column, *fraction, &styles.percent)?;
                }
                Date(at) => {
                    // A date outside Excel's range leaves the cell empty.
                    if let Ok(date) = ExcelDateTime::from_timestamp(time::local_seconds(*at, offset)) {
                        out.write_datetime_with_format(row, column, &date, &styles.date)?;
                    }
                }
                Empty => {}
            }
        }
    }
    out.set_freeze_panes(1, 1)?;
    Ok(())
}

fn columns(list: &[(&str, f64)]) -> Vec<(String, f64)> {
    list.iter().map(|(name, width)| (name.to_string(), *width)).collect()
}

fn results(report: &SessionReport) -> Table {
    let fields = &report.session.settings.join_fields;
    let mut headings = columns(&[("Name", 28.0)]);
    headings.extend(fields.iter().map(|f| (f.label.clone(), 18.0)));
    headings.extend(columns(&[
        ("Status", 15.0),
        ("Points", 9.0),
        ("Max points", 11.0),
        ("Percent", 10.0),
        ("Passed", 8.0),
        ("Answered", 10.0),
        ("Focus losses", 13.0),
        ("Joined", 17.0),
        ("Submitted", 17.0),
    ]));
    headings.extend((1..=report.questions.len()).map(|n| (format!("Q{n}"), 7.0)));

    let responses = sheet::responses(report);
    let rows = sheet::rows(report)
        .into_iter()
        .map(|row| {
            let p = &row.participant;
            let mut cells = vec![Text(p.name.clone())];
            cells.extend(fields.iter().map(|f| Text(p.fields.get(&f.id).cloned().unwrap_or_default())));
            cells.extend([
                Text(sheet::status(p).into()),
                Number(p.points),
                Number(p.max_points),
                stats::percent(p.points, p.max_points).map_or(Empty, |v| Percent(v / 100.0)),
                sheet::result(report, p).map_or(Empty, |r| Text(r.into())),
                count(p.answered),
                count(p.focus_losses),
                Date(p.joined_at),
                p.submitted_at.map_or(Empty, Date),
            ]);
            cells.extend(report.questions.iter().map(|q| {
                let id = q.question.id.as_str();
                if !row.cells.iter().any(|c| c.question_id == id) {
                    return Empty;
                }
                match responses.get(&(p.id.as_str(), id)).map(|r| r.grade) {
                    Some(grade) if grade.verdict == Verdict::Pending => Text("pending".into()),
                    Some(grade) => Number(grade.points),
                    None => Number(0.0),
                }
            }));
            cells
        })
        .collect();
    Table { name: "Results", columns: headings, rows }
}

fn questions(report: &SessionReport) -> Table {
    let rows = report
        .questions
        .iter()
        .zip(1u32..)
        .map(|(s, number)| {
            vec![
                count(number),
                Text(s.question.prompt.clone()),
                Text(sheet::kind(&s.question.kind).into()),
                Number(s.question.points),
                count(s.assigned),
                count(s.answered),
                s.facility.map_or(Empty, Percent),
                s.discrimination.map_or(Empty, |d| Number((d * 100.0).round() / 100.0)),
                Text(sheet::distribution_text(s)),
            ]
        })
        .collect();
    let headings = columns(&[
        ("No.", 6.0),
        ("Question", 60.0),
        ("Type", 16.0),
        ("Points", 8.0),
        ("Assigned", 10.0),
        ("Answered", 10.0),
        ("Average score", 15.0),
        ("Discrimination", 15.0),
        ("Answers given", 70.0),
    ]);
    Table { name: "Questions", columns: headings, rows }
}

fn answers(report: &SessionReport) -> Table {
    let responses = sheet::responses(report);
    let mut rows = Vec::new();
    for row in sheet::rows(report) {
        for (stats, number) in report.questions.iter().zip(1u32..) {
            let question = &stats.question;
            let key = (row.participant.id.as_str(), question.id.as_str());
            let Some(response) = responses.get(&key) else { continue };
            rows.push(vec![
                Text(row.participant.name.clone()),
                count(number),
                Text(question.prompt.clone()),
                Text(sheet::answer_text(question, &response.answer)),
                Text(sheet::verdict(response.grade.verdict).into()),
                Number(response.grade.points),
                Number(response.grade.max_points),
                Text(if response.manual { "Yes" } else { "No" }.into()),
                Text(response.comment.clone()),
                Date(response.answered_at),
            ]);
        }
    }
    let headings = columns(&[
        ("Name", 28.0),
        ("No.", 6.0),
        ("Question", 50.0),
        ("Answer", 40.0),
        ("Verdict", 15.0),
        ("Points", 8.0),
        ("Max points", 11.0),
        ("Marked by hand", 15.0),
        ("Comment", 30.0),
        ("Answered at", 17.0),
    ]);
    Table { name: "Answers", columns: headings, rows }
}

fn workbook(report: &SessionReport, offset: i32) -> Result<Vec<u8>, XlsxError> {
    let styles = Styles::new();
    let mut book = Workbook::new();
    // Taken from the session so the same report always gives the same file.
    if let Ok(created) = ExcelDateTime::from_timestamp(report.session.created_at / 1000) {
        book.set_properties(&DocProperties::new().set_creation_datetime(&created));
    }
    for table in [results(report), questions(report), answers(report)] {
        fill(book.add_worksheet(), &table, &styles, offset)?;
    }
    book.save_to_buffer()
}

/// Sheet names, widths and cell sizes are all within Excel's limits, so writing
/// to memory only fails for a class beyond a million rows or 16 000 columns.
pub(super) fn write(report: &SessionReport, offset: i32) -> Vec<u8> {
    workbook(report, offset).unwrap_or_default()
}
