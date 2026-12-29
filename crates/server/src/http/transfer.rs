//! Importing and exporting quiz files.

use std::collections::HashMap;
use std::sync::Arc;

use airquiz_core::formats::{self, ExportFile, FormatError, Imported, QuizFormat};
use airquiz_core::protocol::{ErrorCode, ImportResult, ImportWarning};
use airquiz_core::{ImageRef, validate};
use airquiz_store::Store;
use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

use super::media::store_image;
use super::quizzes::{images, load};
use super::request::Teacher;
use crate::app::App;
use crate::error::{Failure, Result};

#[derive(Deserialize)]
pub(super) struct ImportQuery {
    #[serde(default)]
    filename: String,
}

pub(super) async fn import(
    State(app): State<Arc<App>>,
    Teacher(user): Teacher,
    Query(query): Query<ImportQuery>,
    bytes: Bytes,
) -> Result<Json<ImportResult>> {
    let store = app.store.clone();
    let (result, stored) = tokio::task::spawn_blocking(move || {
        let imported = formats::import(&query.filename, &bytes).map_err(unreadable)?;
        Ok::<_, Failure>(adopt_images(&store, imported))
    })
    .await
    .map_err(Failure::internal)??;
    let now = app.clock.now();
    app.store.write(move |db| stored.iter().try_for_each(|id| db.record_media(&user.id, id, now))).await?;
    Ok(Json(result))
}

fn unreadable(error: FormatError) -> Failure {
    let code = match error {
        FormatError::TooLarge => ErrorCode::TooLarge,
        _ => ErrorCode::Invalid,
    };
    Failure::new(code, &error.to_string())
}

/// Stores the images found in a file and points the quizzes at them. Images
/// that cannot be used are dropped with a warning.
fn adopt_images(store: &Store, imported: Imported) -> (ImportResult, Vec<String>) {
    let mut warnings = imported.warnings;
    let mut stored = HashMap::<String, ImageRef>::new();
    for (placeholder, content) in imported.media {
        match store_image(store, &content) {
            Ok(image) => {
                stored.insert(placeholder, image);
            }
            Err(failure) => warnings.push(ImportWarning {
                at: None,
                message: format!("An image was left out. {}", failure.0.message),
            }),
        }
    }
    let mut quizzes = imported.quizzes;
    for quiz in &mut quizzes {
        for (_, slot) in images(quiz) {
            let Some(image) = slot.take() else { continue };
            // An image already stored here keeps its reference.
            *slot = stored
                .get(&image.id)
                .map(|found| ImageRef { alt: image.alt.clone(), ..found.clone() })
                .or_else(|| store.media().exists(&image.id).then(|| image.clone()));
            if slot.is_none() {
                warnings.push(ImportWarning {
                    at: None,
                    message: "A picture that was not in the file was left out.".to_owned(),
                });
            }
        }
        validate::tidy_quiz(quiz, true);
    }
    let ids = stored.into_values().map(|image| image.id).collect();
    (ImportResult { format: imported.format.to_owned(), quizzes, warnings }, ids)
}

#[derive(Deserialize)]
pub(super) struct ExportQuery {
    format: String,
}

fn quiz_format(name: &str) -> Result<QuizFormat> {
    Ok(match name {
        "airquiz" => QuizFormat::AirQuiz,
        "json" => QuizFormat::Json,
        "csv" => QuizFormat::Csv,
        "gift" => QuizFormat::Gift,
        "aiken" => QuizFormat::Aiken,
        "moodle" => QuizFormat::Moodle,
        _ => return Err(Failure::bad_request("Unknown export format.")),
    })
}

pub(super) async fn export(
    State(app): State<Arc<App>>,
    Teacher(user): Teacher,
    Path(id): Path<String>,
    Query(query): Query<ExportQuery>,
) -> Result<Response> {
    let format = quiz_format(&query.format)?;
    let quiz = load(&app, &user, id).await?;
    let store = app.store.clone();
    let file = tokio::task::spawn_blocking(move || {
        formats::export(&quiz, format, &|image| store.media().read(image))
    })
    .await
    .map_err(Failure::internal)?
    .map_err(unreadable)?
    .0;
    Ok(download(file))
}

pub(super) fn download(file: ExportFile) -> Response {
    let headers = [
        (header::CONTENT_TYPE, file.content_type.to_owned()),
        (header::CONTENT_DISPOSITION, attachment(&file.filename)),
    ];
    (headers, file.bytes).into_response()
}

/// Headers are ASCII: offer a plain name and the real one percent-encoded.
fn attachment(filename: &str) -> String {
    let plain: String = filename
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || " ._-()".contains(c) { c } else { '_' })
        .collect();
    let encoded: String = filename
        .bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"._-".contains(&b) {
                char::from(b).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect();
    format!("attachment; filename=\"{plain}\"; filename*=UTF-8''{encoded}")
}

#[cfg(test)]
mod tests {
    use super::attachment;

    #[test]
    fn download_names_cannot_break_out_of_the_header() {
        let value = attachment("é\"\r\n.csv");
        assert!(value.is_ascii() && !value.contains(['\r', '\n']));
        assert!(value.contains("filename=\"____.csv\""));
        assert!(value.ends_with("%C3%A9%22%0D%0A.csv"));
    }
}
