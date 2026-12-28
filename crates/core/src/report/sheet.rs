//! The wording and ordering that the three report files share.

use std::collections::HashMap;

use super::stats;
use crate::formats::fold::fold;
use crate::model::*;
use crate::protocol::*;

/// Participants by name, the order a register is read in.
pub(super) fn rows(report: &SessionReport) -> Vec<&SheetRow> {
    let mut rows: Vec<&SheetRow> = report.rows.iter().collect();
    rows.sort_by_cached_key(|r| (fold(&r.participant.name), r.participant.id.clone()));
    rows
}

pub(super) fn responses(report: &SessionReport) -> HashMap<(&str, &str), &Response> {
    report.responses.iter().map(|r| ((r.participant_id.as_str(), r.question_id.as_str()), r)).collect()
}

/// What one participant's cell for one question shows.
pub(super) enum Mark {
    /// Not on their paper, or a poll.
    Empty,
    Pending,
    Points(f64),
}

pub(super) fn mark(
    row: &SheetRow,
    question: &Question,
    responses: &HashMap<(&str, &str), &Response>,
) -> Mark {
    let id = question.id.as_str();
    let assigned = row.cells.iter().any(|c| c.question_id == id);
    if !assigned || matches!(question.kind, QuestionKind::Poll { .. }) {
        return Mark::Empty;
    }
    match responses.get(&(row.participant.id.as_str(), id)).map(|r| r.grade) {
        Some(grade) if grade.verdict == Verdict::Pending => Mark::Pending,
        Some(grade) => Mark::Points(grade.points),
        None => Mark::Points(0.0),
    }
}

pub(super) fn status(participant: &Participant) -> &'static str {
    match participant.status {
        ParticipantStatus::Waiting => "Waiting",
        ParticipantStatus::Working => "Not submitted",
        ParticipantStatus::Submitted => "Submitted",
        ParticipantStatus::Removed => "Removed",
    }
}

/// `None` without a pass mark or without anything to mark.
pub(super) fn result(report: &SessionReport, participant: &Participant) -> Option<&'static str> {
    let mark = report.session.settings.pass_percent?;
    let percent = stats::percent(participant.points, participant.max_points)?;
    Some(if stats::passed(percent, mark) { "Yes" } else { "No" })
}

pub(super) fn verdict(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Correct => "Correct",
        Verdict::Partial => "Partly correct",
        Verdict::Incorrect => "Incorrect",
        Verdict::Pending => "To be marked",
        Verdict::Ungraded => "Not marked",
        Verdict::Blank => "No answer",
    }
}

pub(super) fn kind(kind: &QuestionKind) -> &'static str {
    use QuestionKind::*;
    match kind {
        SingleChoice { .. } => "Single choice",
        MultipleChoice { .. } => "Multiple choice",
        TrueFalse { .. } => "True or false",
        ShortAnswer { .. } => "Short answer",
        Numeric { .. } => "Number",
        Ordering { .. } => "Ordering",
        Matching { .. } => "Matching",
        OpenText { .. } => "Open answer",
        Poll { .. } => "Poll",
    }
}

fn label<'a>(choices: impl IntoIterator<Item = &'a Choice>, id: &str) -> String {
    choices
        .into_iter()
        .zip(1..)
        .find(|(c, _)| c.id == id)
        .map(|(c, position)| if c.text.is_empty() { format!("Option {position}") } else { c.text.clone() })
        .unwrap_or_default()
}

/// An answer in words.
pub(super) fn answer_text(question: &Question, answer: &Answer) -> String {
    use QuestionKind::*;
    let options: &[Choice] = match &question.kind {
        SingleChoice { options, .. } | MultipleChoice { options, .. } | Poll { options, .. } => options,
        Ordering { items, .. } => items,
        _ => &[],
    };
    match answer {
        Answer::Choice { id } => label(options, id),
        Answer::Choices { ids } => ids.iter().map(|id| label(options, id)).collect::<Vec<_>>().join("; "),
        Answer::Bool { value } => if *value { "True" } else { "False" }.to_string(),
        Answer::Text { value } => value.clone(),
        Answer::Number { value } => match &question.kind {
            Numeric { unit, .. } if !unit.is_empty() => format!("{value} {unit}"),
            _ => value.to_string(),
        },
        Answer::Order { ids } => ids.iter().map(|id| label(options, id)).collect::<Vec<_>>().join(" > "),
        Answer::Pairs { pairs: given } => {
            let Matching { pairs, .. } = &question.kind else { return String::new() };
            given
                .iter()
                .map(|(left, right)| {
                    format!(
                        "{} -> {}",
                        label(pairs.iter().map(|p| &p.left), left),
                        label(pairs.iter().map(|p| &p.right), right)
                    )
                })
                .collect::<Vec<_>>()
                .join("; ")
        }
    }
}

/// `Algiers: 12 (correct); Oran: 3`
pub(super) fn distribution_text(stats: &QuestionStats) -> String {
    stats
        .distribution
        .iter()
        .map(|a| format!("{}: {}{}", a.label, a.count, if a.correct { " (correct)" } else { "" }))
        .collect::<Vec<_>>()
        .join("; ")
}
