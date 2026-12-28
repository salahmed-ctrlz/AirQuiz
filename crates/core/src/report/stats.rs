//! Class statistics.

use std::collections::{HashMap, HashSet};

use super::distribution;
use crate::model::*;
use crate::protocol::*;

/// Fewer participants than this make the upper and lower groups meaningless.
const MIN_FOR_DISCRIMINATION: usize = 10;
const GROUP_SHARE: f64 = 0.27;

pub(super) fn percent(points: f64, max_points: f64) -> Option<f64> {
    (max_points > 0.0).then_some(points / max_points * 100.0)
}

/// Tolerates rounding, so 49.9999999 meets a pass mark of 50.
pub(super) fn passed(percent: f64, pass_percent: u32) -> bool {
    percent + 1e-9 >= f64::from(pass_percent)
}

fn mean(values: &[f64]) -> Option<f64> {
    (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
}

pub(super) struct Class<'a> {
    participants: Vec<&'a SheetRow>,
    responses: HashMap<(&'a str, &'a str), &'a Response>,
    assigned: HashMap<&'a str, HashSet<&'a str>>,
}

impl<'a> Class<'a> {
    pub fn new(rows: &'a [SheetRow], responses: &'a [Response]) -> Self {
        let participants: Vec<_> =
            rows.iter().filter(|r| r.participant.status != ParticipantStatus::Removed).collect();
        let mut assigned: HashMap<&str, HashSet<&str>> = HashMap::new();
        for row in &participants {
            for cell in &row.cells {
                assigned.entry(&cell.question_id).or_default().insert(&row.participant.id);
            }
        }
        let responses =
            responses.iter().map(|r| ((r.participant_id.as_str(), r.question_id.as_str()), r)).collect();
        Self { participants, responses, assigned }
    }

    pub fn summary(&self, pass_percent: Option<u32>) -> ReportSummary {
        let mut percents: Vec<f64> = self
            .participants
            .iter()
            .filter_map(|r| percent(r.participant.points, r.participant.max_points))
            .collect();
        percents.sort_by(f64::total_cmp);
        let average = mean(&percents);
        let median = (!percents.is_empty()).then(|| {
            let middle = percents.len() / 2;
            if percents.len() % 2 == 0 {
                (percents[middle - 1] + percents[middle]) / 2.0
            } else {
                percents[middle]
            }
        });
        // Population deviation: the class is the whole population, not a sample.
        let std_dev = average.and_then(|average| {
            mean(&percents.iter().map(|p| (p - average).powi(2)).collect::<Vec<_>>()).map(f64::sqrt)
        });
        let mut histogram = vec![0; 10];
        for p in &percents {
            histogram[((p / 10.0 + 1e-9).max(0.0) as usize).min(9)] += 1;
        }
        let count = |wanted: &dyn Fn(&Participant) -> bool| {
            self.participants.iter().filter(|r| wanted(&r.participant)).count() as u32
        };
        ReportSummary {
            participants: self.participants.len() as u32,
            submitted: count(&|p| p.status == ParticipantStatus::Submitted),
            mean_percent: average,
            median_percent: median,
            min_percent: percents.first().copied(),
            max_percent: percents.last().copied(),
            std_dev,
            passed: pass_percent.map(|mark| percents.iter().filter(|&&p| passed(p, mark)).count() as u32),
            pending: self.participants.iter().map(|r| r.participant.pending).sum(),
            histogram,
        }
    }

    pub fn question(&self, question: &Question) -> QuestionStats {
        let id = question.id.as_str();
        let assigned = self.assigned.get(id);
        let responses: Vec<&Response> = assigned
            .into_iter()
            .flatten()
            .filter_map(|&participant| self.responses.get(&(participant, id)).copied())
            .filter(|r| r.grade.verdict != Verdict::Blank)
            .collect();
        let answers: Vec<&Answer> = responses.iter().map(|r| &r.answer).collect();
        let graded = !matches!(question.kind, QuestionKind::Poll { .. });
        let facility = graded.then(|| self.facility(id, self.participants.iter().copied())).flatten();
        QuestionStats {
            question: question.clone(),
            assigned: assigned.map_or(0, |a| a.len() as u32),
            answered: answers.len() as u32,
            facility,
            discrimination: graded.then(|| self.discrimination(id)).flatten(),
            distribution: distribution(question, &answers),
        }
    }

    /// Mean share of the points over those assigned the question. A blank is
    /// zero; an answer the teacher has not marked yet is not counted.
    fn facility<'r>(&self, question: &str, among: impl Iterator<Item = &'r SheetRow>) -> Option<f64> {
        let assigned = self.assigned.get(question)?;
        let shares: Vec<f64> = among
            .filter(|row| assigned.contains(row.participant.id.as_str()))
            .filter_map(|row| match self.responses.get(&(row.participant.id.as_str(), question)) {
                Some(response) => share(&response.grade),
                None => Some(0.0),
            })
            .collect();
        mean(&shares)
    }

    fn discrimination(&self, question: &str) -> Option<f64> {
        let mut ranked: Vec<(f64, &SheetRow)> = self
            .participants
            .iter()
            .filter_map(|&r| Some((percent(r.participant.points, r.participant.max_points)?, r)))
            .collect();
        if ranked.len() < MIN_FOR_DISCRIMINATION {
            return None;
        }
        // Ties are broken by id so the same data always gives the same figure.
        ranked.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.participant.id.cmp(&b.1.participant.id)));
        let group = ((ranked.len() as f64 * GROUP_SHARE).round() as usize).max(1);
        let upper = self.facility(question, ranked.iter().take(group).map(|r| r.1))?;
        let lower = self.facility(question, ranked.iter().rev().take(group).map(|r| r.1))?;
        Some(upper - lower)
    }
}

fn share(grade: &Grade) -> Option<f64> {
    match grade.verdict {
        Verdict::Pending | Verdict::Ungraded => None,
        _ if grade.max_points > 0.0 => Some((grade.points / grade.max_points).clamp(0.0, 1.0)),
        verdict => Some(f64::from(u8::from(verdict == Verdict::Correct))),
    }
}
