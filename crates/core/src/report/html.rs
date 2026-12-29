//! A self-contained A4 page to print or keep: inline CSS, no scripts, nothing
//! fetched. Every user string is escaped and laid out with `dir="auto"`.

use std::fmt::Write;

use super::{sheet, stats, time};
use crate::formats::html::escape;
use crate::model::*;
use crate::protocol::*;

const STYLE: &str = include_str!("report.css");

/// One shape per verdict, so the sheet reads in black and white.
const MARKS: &str = r##"<svg width="0" height="0" style="position:absolute" aria-hidden="true">
<symbol id="correct" viewBox="0 0 12 12"><circle cx="6" cy="6" r="5" class="fill"/></symbol>
<symbol id="partial" viewBox="0 0 12 12"><circle cx="6" cy="6" r="4.5" class="ring"/><path d="M6 1.500A4.500 4.500 0 0 0 6 10.500Z" class="fill"/></symbol>
<symbol id="incorrect" viewBox="0 0 12 12"><circle cx="6" cy="6" r="4.5" class="ring"/><path d="M3 9 9 3" class="ring"/></symbol>
<symbol id="pending" viewBox="0 0 12 12"><circle cx="6" cy="6" r="4.5" class="ring"/><circle cx="6" cy="6" r="1.5" class="fill"/></symbol>
<symbol id="blank" viewBox="0 0 12 12"><circle cx="6" cy="6" r="4.5" class="ring faint"/></symbol>
</svg>
"##;

fn mark_id(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Correct => "correct",
        Verdict::Partial => "partial",
        Verdict::Incorrect => "incorrect",
        Verdict::Pending | Verdict::Ungraded => "pending",
        Verdict::Blank => "blank",
    }
}

fn mark(out: &mut String, verdict: Verdict) {
    let _ = write!(
        out,
        "<svg class=\"mark\" role=\"img\" aria-label=\"{}\"><use href=\"#{}\"/></svg>",
        sheet::verdict(verdict),
        mark_id(verdict)
    );
}

fn percent_text(value: Option<f64>) -> String {
    value.map_or_else(|| "-".to_string(), |v| format!("{v:.0}%"))
}

fn summary(out: &mut String, report: &SessionReport) {
    let s = &report.summary;
    let mut lines = vec![
        ("Participants", s.participants.to_string()),
        ("Submitted", s.submitted.to_string()),
        ("Average", percent_text(s.mean_percent)),
        ("Median", percent_text(s.median_percent)),
        ("Lowest", percent_text(s.min_percent)),
        ("Highest", percent_text(s.max_percent)),
        ("Standard deviation", s.std_dev.map_or_else(|| "-".to_string(), |v| format!("{v:.1}%"))),
    ];
    if let (Some(passed), Some(mark)) = (s.passed, report.session.settings.pass_percent) {
        lines.push(("Passed", format!("{passed} (pass mark {mark}%)")));
    }
    if s.pending > 0 {
        lines.push(("Answers still to be marked", s.pending.to_string()));
    }
    out.push_str("<h2>Summary</h2>\n<table class=\"summary\">\n");
    for (name, value) in lines {
        let _ = writeln!(out, "<tr><th scope=\"row\">{name}</th><td>{value}</td></tr>");
    }
    out.push_str("</table>\n");
}

fn histogram(out: &mut String, bins: &[u32]) {
    const WIDTH: u32 = 60;
    const HEIGHT: u32 = 110;
    let tallest = bins.iter().copied().max().unwrap_or(0).max(1);
    out.push_str("<h2>Score distribution</h2>\n");
    let _ = write!(
        out,
        "<svg class=\"histogram\" viewBox=\"0 0 {} {}\" role=\"img\" aria-label=\"Participants per score range\">",
        WIDTH * bins.len() as u32,
        HEIGHT + 34
    );
    for (i, &n) in (0u32..).zip(bins) {
        let height = (u64::from(n) * u64::from(HEIGHT - 16) / u64::from(tallest)) as u32;
        let (x, middle) = (i * WIDTH, i * WIDTH + WIDTH / 2);
        let range = if i == 9 { "90-100".to_string() } else { format!("{}-{}", i * 10, i * 10 + 9) };
        let _ = write!(
            out,
            "<rect class=\"fill\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{height}\"/>\
             <text x=\"{middle}\" y=\"{}\">{n}</text><text x=\"{middle}\" y=\"{}\">{range}%</text>",
            x + 8,
            HEIGHT - height,
            WIDTH - 16,
            HEIGHT - height - 4,
            HEIGHT + 18,
        );
    }
    let end = WIDTH * bins.len() as u32;
    let _ = writeln!(out, "<line x1=\"0\" x2=\"{end}\" y1=\"{HEIGHT}\" y2=\"{HEIGHT}\"/></svg>");
}

fn results(out: &mut String, report: &SessionReport) {
    let fields = &report.session.settings.join_fields;
    let pass_mark = report.session.settings.pass_percent.is_some();
    out.push_str("<h2>Results</h2>\n<table>\n<thead><tr><th>Name</th>");
    for field in fields {
        let _ = write!(out, "<th dir=\"auto\">{}</th>", escape(&field.label));
    }
    out.push_str("<th class=\"num\">Points</th><th class=\"num\">Percent</th>");
    if pass_mark {
        out.push_str("<th>Passed</th>");
    }
    out.push_str("<th>Status</th><th>Answers</th></tr></thead>\n<tbody>\n");
    for row in sheet::rows(report) {
        let p = &row.participant;
        let _ = write!(out, "<tr><td dir=\"auto\">{}</td>", escape(&p.name));
        for field in fields {
            let value = p.fields.get(&field.id).map_or("", String::as_str);
            let _ = write!(out, "<td dir=\"auto\">{}</td>", escape(value));
        }
        let _ = write!(
            out,
            "<td class=\"num\">{} / {}</td><td class=\"num\">{}</td>",
            super::csv::rounded(p.points),
            super::csv::rounded(p.max_points),
            percent_text(stats::percent(p.points, p.max_points))
        );
        if pass_mark {
            let _ = write!(out, "<td>{}</td>", sheet::result(report, p).unwrap_or("-"));
        }
        let _ = write!(out, "<td>{}</td><td class=\"answers\">", sheet::status(p));
        for cell in &row.cells {
            mark(out, cell.verdict);
        }
        out.push_str("</td></tr>\n");
    }
    out.push_str(
        "</tbody>\n</table>\n<p class=\"key\">Answers are in each participant's own question order.",
    );
    for verdict in [Verdict::Correct, Verdict::Partial, Verdict::Incorrect, Verdict::Pending, Verdict::Blank]
    {
        out.push_str(" <span>");
        mark(out, verdict);
        out.push_str(if verdict == Verdict::Pending { "Not marked" } else { sheet::verdict(verdict) });
        out.push_str("</span>");
    }
    out.push_str("</p>\n");
}

fn questions(out: &mut String, report: &SessionReport) {
    out.push_str(
        "<h2>Questions</h2>\n<table>\n<thead><tr><th class=\"num\">No.</th><th>Question and answers given</th>\
         <th class=\"num\">Answered</th><th class=\"num\">Average</th>\
         <th class=\"num\">Discrimination</th></tr></thead>\n<tbody>\n",
    );
    for (s, number) in report.questions.iter().zip(1u32..) {
        let _ = write!(
            out,
            "<tr><td class=\"num\">{number}</td><td><div dir=\"auto\" class=\"prompt\">{}</div><ul>",
            escape(&s.question.prompt)
        );
        for answer in &s.distribution {
            let _ = write!(
                out,
                "<li{}><span dir=\"auto\">{}</span>: {}{}</li>",
                if answer.correct { " class=\"right\"" } else { "" },
                escape(&answer.label),
                answer.count,
                if answer.correct { " (correct)" } else { "" }
            );
        }
        let _ = writeln!(
            out,
            "</ul></td><td class=\"num\">{} / {}</td><td class=\"num\">{}</td><td class=\"num\">{}</td></tr>",
            s.answered,
            s.assigned,
            percent_text(s.facility.map(|f| f * 100.0)),
            s.discrimination.map_or_else(|| "-".to_string(), |d| format!("{d:.2}"))
        );
    }
    out.push_str("</tbody>\n</table>\n");
}

pub(super) fn write(report: &SessionReport, offset: i32) -> Vec<u8> {
    let session = &report.session;
    let title = escape(&session.title);
    let date = time::format(session.started_at.unwrap_or(session.created_at), offset);
    let mut out = format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'\">\n\
         <title>{title} - results</title>\n<style>\n{STYLE}</style>\n</head>\n<body>\n{MARKS}<header>\n"
    );
    if !report.organisation.is_empty() {
        let _ = writeln!(out, "<p dir=\"auto\">{}</p>", escape(&report.organisation));
    }
    let _ = writeln!(out, "<h1 dir=\"auto\">{title}</h1>\n<p>{date}</p>\n</header>");
    summary(&mut out, report);
    histogram(&mut out, &report.summary.histogram);
    results(&mut out, report);
    questions(&mut out, report);
    out.push_str("</body>\n</html>\n");
    out.into_bytes()
}
