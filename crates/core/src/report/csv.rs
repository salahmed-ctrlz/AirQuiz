//! One row per participant, one column per question holding the points.

use super::{sheet, stats, time};
use crate::formats::table_guard as guard;
use crate::protocol::*;

const HEADER_PROMPT_CHARS: usize = 60;

pub(super) fn write(report: &SessionReport, offset: i32) -> Vec<u8> {
    let fields = &report.session.settings.join_fields;
    let mut header = vec!["Name".to_string()];
    header.extend(fields.iter().map(|f| guard(&f.label)));
    header.extend(
        ["Status", "Points", "Max points", "Percent", "Passed", "Answered", "Focus losses", "Joined", "Submitted"]
            .map(String::from),
    );
    header.extend(report.questions.iter().zip(1..).map(|(q, number)| {
        let prompt: String = q.question.prompt.chars().take(HEADER_PROMPT_CHARS).collect();
        format!("Q{number}. {}", prompt.replace(['\r', '\n'], " "))
    }));

    let responses = sheet::responses(report);
    let mut lines = vec![header];
    for row in sheet::rows(report) {
        let p = &row.participant;
        let mut line = vec![guard(&p.name)];
        line.extend(fields.iter().map(|f| guard(p.fields.get(&f.id).map_or("", String::as_str))));
        line.extend([
            sheet::status(p).to_string(),
            rounded(p.points),
            rounded(p.max_points),
            stats::percent(p.points, p.max_points).map(rounded).unwrap_or_default(),
            sheet::result(report, p).unwrap_or_default().to_string(),
            p.answered.to_string(),
            p.focus_losses.to_string(),
            time::format(p.joined_at, offset),
            p.submitted_at.map(|at| time::format(at, offset)).unwrap_or_default(),
        ]);
        line.extend(report.questions.iter().map(|q| {
            let id = q.question.id.as_str();
            if !row.cells.iter().any(|c| c.question_id == id) {
                return String::new();
            }
            match responses.get(&(p.id.as_str(), id)).map(|r| r.grade) {
                Some(grade) if grade.verdict == crate::model::Verdict::Pending => "pending".to_string(),
                Some(grade) => rounded(grade.points),
                None => "0".to_string(),
            }
        }));
        lines.push(line);
    }

    let mut writer = ::csv::Writer::from_writer(vec![0xEF, 0xBB, 0xBF]);
    for line in lines {
        // Writing to memory with equal-length records cannot fail.
        let _ = writer.write_record(&line);
    }
    writer.into_inner().unwrap_or_default()
}

/// Two decimals at most, without trailing zeros.
pub(super) fn rounded(value: f64) -> String {
    ((value * 100.0).round() / 100.0 + 0.0).to_string()
}
