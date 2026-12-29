//! Class statistics and report files.

mod csv;
mod distribution;
mod html;
mod sheet;
mod stats;
mod time;
mod xlsx;

use crate::formats::{ExportFile, file_stem};
use crate::model::*;
use crate::protocol::*;

pub use distribution::distribution;

/// Removed participants stay in `rows` but count towards no statistic.
pub fn build(
    session: Session,
    organisation: String,
    questions: &[Question],
    rows: Vec<SheetRow>,
    responses: Vec<Response>,
) -> SessionReport {
    let (summary, questions) = {
        let class = stats::Class::new(&rows, &responses);
        let questions = questions.iter().map(|q| class.question(q)).collect();
        (class.summary(session.settings.pass_percent), questions)
    };
    SessionReport { session, organisation, summary, questions, rows, responses }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportFormat {
    Csv,
    Xlsx,
    Html,
}

/// `utc_offset_minutes` places the dates in the teacher's time zone.
pub fn export(report: &SessionReport, format: ReportFormat, utc_offset_minutes: i32) -> ExportFile {
    let (bytes, extension, content_type) = match format {
        ReportFormat::Csv => (csv::write(report, utc_offset_minutes), "csv", "text/csv; charset=utf-8"),
        ReportFormat::Xlsx => (
            xlsx::write(report, utc_offset_minutes),
            "xlsx",
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        ),
        ReportFormat::Html => (html::write(report, utc_offset_minutes), "html", "text/html; charset=utf-8"),
    };
    let stem = file_stem(&report.session.title, "session");
    ExportFile { filename: format!("{stem}-results.{extension}"), content_type, bytes }
}
