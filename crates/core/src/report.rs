//! Class statistics and report files.

use crate::formats::ExportFile;
use crate::model::*;
use crate::protocol::*;

pub fn build(
    _session: Session,
    _organisation: String,
    _questions: &[Question],
    _rows: Vec<SheetRow>,
    _responses: Vec<Response>,
) -> SessionReport {
    todo!()
}

pub fn distribution(_question: &Question, _answers: &[&Answer]) -> Vec<AnswerCount> {
    todo!()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportFormat {
    Csv,
    Xlsx,
    Html,
}

/// `utc_offset_minutes` places the dates in the teacher's time zone.
pub fn export(_report: &SessionReport, _format: ReportFormat, _utc_offset_minutes: i32) -> ExportFile {
    todo!()
}
