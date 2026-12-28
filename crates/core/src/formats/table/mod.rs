//! The spreadsheet layout shared by CSV and XLSX:
//! `type,question,option1..option10,correct,points,explanation,tags,time`.

pub(super) mod csv;
mod row;
pub(crate) mod write;
pub(super) mod xlsx;

use super::fold::fold;
use super::sink::{self, Sink};
use super::FormatError;
use crate::model::*;

pub(super) const MAX_OPTIONS: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Column {
    Type,
    Question,
    Option(usize),
    Correct,
    Points,
    Explanation,
    Tags,
    Time,
}

/// English, French, Spanish and Arabic header names, compared without accents.
fn column(header: &str) -> Option<Column> {
    let name = fold(&header.replace(['_', '-', '*', ':'], " "));
    let exact = match name.as_str() {
        "type" | "question type" | "tipo" | "type de question" | "النوع" | "نوع" | "نوع السؤال" => {
            Column::Type
        }
        "question" | "questions" | "question text" | "prompt" | "text" | "intitule" | "enonce"
        | "pregunta" | "السؤال" | "سؤال" | "نص السؤال" => Column::Question,
        "correct" | "answer" | "correct answer" | "correct answers" | "answers" | "reponse"
        | "bonne reponse" | "reponse correcte" | "respuesta" | "respuesta correcta" | "correcta"
        | "الاجابة" | "الاجابة الصحيحة" | "الجواب" | "الجواب الصحيح" => Column::Correct,
        "points" | "point" | "score" | "marks" | "bareme" | "note" | "puntos" | "النقاط" | "نقاط"
        | "الدرجة" | "العلامة" => Column::Points,
        "explanation" | "feedback" | "explication" | "explicacion" | "الشرح" | "شرح" | "التفسير" => {
            Column::Explanation
        }
        "tags" | "tag" | "category" | "categorie" | "mots cles" | "etiquetas" | "الوسوم" | "وسوم" => {
            Column::Tags
        }
        "time" | "time limit" | "seconds" | "duree" | "temps" | "tiempo" | "الوقت" | "الزمن" => Column::Time,
        _ => return option_column(&name),
    };
    Some(exact)
}

fn option_column(name: &str) -> Option<Column> {
    const WORDS: [&str; 6] = ["option", "choice", "choix", "opcion", "الخيار", "خيار"];
    let number = WORDS.iter().find_map(|w| name.strip_prefix(w))?.trim();
    let number: usize = number.parse().ok()?;
    (1..=MAX_OPTIONS).contains(&number).then(|| Column::Option(number - 1))
}

struct Layout(Vec<Option<Column>>);

impl Layout {
    /// A header needs the question column and something to answer it with.
    fn from_header<S: AsRef<str>>(cells: &[S]) -> Option<Self> {
        let columns: Vec<_> = cells.iter().map(|c| column(c.as_ref())).collect();
        let has = |wanted: fn(&Column) -> bool| columns.iter().flatten().any(wanted);
        let answerable = has(|c| matches!(c, Column::Option(_) | Column::Correct | Column::Type));
        (has(|c| *c == Column::Question) && answerable).then_some(Self(columns))
    }

    fn recognised(&self) -> usize {
        self.0.iter().flatten().count()
    }
}

#[derive(Default)]
struct Row {
    kind: String,
    question: String,
    options: Vec<String>,
    correct: String,
    points: String,
    explanation: String,
    tags: String,
    time: String,
}

/// Turns rows (header first) into questions. `at` in warnings counts questions.
fn build(
    rows: impl Iterator<Item = Vec<String>>,
    title: &str,
    sink: &mut Sink,
) -> Result<Quiz, FormatError> {
    let mut rows = rows.filter(|r| r.iter().any(|c| !c.trim().is_empty()));
    let header = rows.next().ok_or(FormatError::Empty)?;
    let layout = Layout::from_header(&header).ok_or_else(|| {
        FormatError::Malformed("the first row must name the columns, including \"question\"".into())
    })?;
    let mut questions = Vec::new();
    for (at, cells) in (1..).zip(rows) {
        let mut row = Row { options: vec![String::new(); MAX_OPTIONS], ..Row::default() };
        for (column, cell) in layout.0.iter().zip(cells) {
            let cell = unguard(cell.trim()).to_string();
            match column {
                Some(Column::Type) => row.kind = cell,
                Some(Column::Question) => row.question = cell,
                Some(Column::Option(i)) => row.options[*i] = cell,
                Some(Column::Correct) => row.correct = cell,
                Some(Column::Points) => row.points = cell,
                Some(Column::Explanation) => row.explanation = cell,
                Some(Column::Tags) => row.tags = cell,
                Some(Column::Time) => row.time = cell,
                None => {}
            }
        }
        row.options.retain(|o| !o.is_empty());
        match row::question(row, at, sink) {
            Ok(question) => sink.push(&mut questions, at, question),
            Err(why) => sink.warn(at, format!("question left out: {why}")),
        }
    }
    Ok(sink::quiz(title, questions))
}

/// Removes the apostrophe our export puts in front of formula-like text.
fn unguard(cell: &str) -> &str {
    match cell.strip_prefix('\'') {
        Some(rest) if rest.starts_with(['=', '+', '-', '@']) => rest,
        _ => cell,
    }
}
