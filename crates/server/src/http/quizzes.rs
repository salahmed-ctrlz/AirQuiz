//! The quiz library.

use std::sync::Arc;

use airquiz_core::protocol::{Issue, IssueCode, User};
use airquiz_core::{ImageRef, Question, QuestionKind, Quiz, QuizSummary, validate};
use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use serde::Deserialize;

use super::request::{Body, Teacher};
use crate::app::App;
use crate::error::{Failure, Result};
use crate::ids;

#[derive(Deserialize)]
pub(super) struct Search {
    #[serde(default)]
    q: String,
}

pub(super) async fn list(
    State(app): State<Arc<App>>,
    Teacher(user): Teacher,
    Query(search): Query<Search>,
) -> Result<Json<Vec<QuizSummary>>> {
    let needle = search.q.trim().to_lowercase();
    let quizzes = app.store.read(move |db| db.quizzes(&user.id)).await?;
    let found = |quiz: &Quiz| {
        needle.is_empty()
            || [&quiz.title, &quiz.description]
                .into_iter()
                .chain(&quiz.tags)
                .any(|text| text.to_lowercase().contains(&needle))
    };
    Ok(Json(quizzes.into_iter().filter(found).map(summarise).collect()))
}

fn summarise(quiz: Quiz) -> QuizSummary {
    let total_points = quiz
        .questions
        .iter()
        .filter(|question| !matches!(question.kind, QuestionKind::Poll { .. }))
        .map(|question| question.points)
        .sum::<f64>()
        + 0.0;
    QuizSummary {
        id: quiz.id,
        title: quiz.title,
        description: quiz.description,
        tags: quiz.tags,
        question_count: quiz.questions.len() as u32,
        total_points,
        updated_at: quiz.updated_at,
    }
}

pub(super) async fn load(app: &App, user: &User, id: String) -> Result<Quiz> {
    let owner = user.id.clone();
    app.store.read(move |db| db.quiz(&owner, &id)).await?.ok_or_else(Failure::not_found)
}

pub(super) async fn read(
    State(app): State<Arc<App>>,
    Teacher(user): Teacher,
    Path(id): Path<String>,
) -> Result<Json<Quiz>> {
    Ok(Json(load(&app, &user, id).await?))
}

pub(super) async fn create(
    State(app): State<Arc<App>>,
    Teacher(user): Teacher,
    Body(mut quiz): Body<Quiz>,
) -> Result<Json<Quiz>> {
    // Students see choice ids, so ids chosen elsewhere are replaced.
    validate::tidy_quiz(&mut quiz, true);
    check(&app, &quiz)?;
    insert(&app, user.id, quiz).await.map(Json)
}

async fn insert(app: &App, owner: String, mut quiz: Quiz) -> Result<Quiz> {
    quiz.id = ids::new_id();
    quiz.created_at = app.clock.now();
    quiz.updated_at = quiz.created_at;
    let stored = quiz.clone();
    app.store.write(move |db| db.insert_quiz(&owner, &stored)).await?;
    Ok(quiz)
}

pub(super) async fn update(
    State(app): State<Arc<App>>,
    Teacher(user): Teacher,
    Path(id): Path<String>,
    Body(mut quiz): Body<Quiz>,
) -> Result<Json<Quiz>> {
    let existing = load(&app, &user, id).await?;
    let expected = quiz.updated_at;
    validate::tidy_quiz(&mut quiz, false);
    check(&app, &quiz)?;
    quiz.id = existing.id;
    quiz.created_at = existing.created_at;
    // Always moves forward, so that a second save in the same millisecond conflicts.
    quiz.updated_at = app.clock.now().max(existing.updated_at + 1);
    let stored = quiz.clone();
    app.store.write(move |db| db.update_quiz(&user.id, &stored, expected)).await?;
    Ok(Json(quiz))
}

pub(super) async fn delete(
    State(app): State<Arc<App>>,
    Teacher(user): Teacher,
    Path(id): Path<String>,
) -> Result<StatusCode> {
    app.store.write(move |db| db.delete_quiz(&user.id, &id)).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub(super) async fn duplicate(
    State(app): State<Arc<App>>,
    Teacher(user): Teacher,
    Path(id): Path<String>,
) -> Result<Json<Quiz>> {
    let original = load(&app, &user, id).await?;
    let mut copy = original.clone();
    copy.title = format!("{} (copy)", original.title);
    // A title already at the length limit stays as it is.
    if validate::check_quiz(&copy).is_err() {
        copy.title = original.title;
    }
    insert(&app, user.id, copy).await.map(Json)
}

/// Every place a quiz can hold an image, with the path used in issues.
pub(super) fn images(quiz: &mut Quiz) -> Vec<(String, &mut Option<ImageRef>)> {
    let mut found = Vec::new();
    for (index, question) in quiz.questions.iter_mut().enumerate() {
        let path = format!("questions.{index}");
        let Question { image, kind, .. } = question;
        found.push((format!("{path}.image"), image));
        let choices: Vec<_> = match kind {
            QuestionKind::SingleChoice { options, .. }
            | QuestionKind::MultipleChoice { options, .. }
            | QuestionKind::Poll { options, .. } => options.iter_mut().collect(),
            QuestionKind::Ordering { items, .. } => items.iter_mut().collect(),
            QuestionKind::Matching { pairs, .. } => {
                pairs.iter_mut().flat_map(|pair| [&mut pair.left, &mut pair.right]).collect()
            }
            _ => Vec::new(),
        };
        for (number, choice) in choices.into_iter().enumerate() {
            found.push((format!("{path}.options.{number}.image"), &mut choice.image));
        }
    }
    found
}

/// The rules of a quiz, plus: every image it mentions must be stored here.
fn check(app: &App, quiz: &Quiz) -> Result<()> {
    validate::check_quiz(quiz).map_err(Failure::invalid)?;
    let mut copy = quiz.clone();
    let missing: Vec<Issue> = images(&mut copy)
        .into_iter()
        .filter(|(_, image)| image.as_ref().is_some_and(|image| !app.store.media().exists(&image.id)))
        .map(|(path, _)| Issue { path, code: IssueCode::UnknownReference })
        .collect();
    if missing.is_empty() { Ok(()) } else { Err(Failure::invalid(missing)) }
}
