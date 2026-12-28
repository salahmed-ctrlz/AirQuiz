//! Image upload and delivery.

use std::sync::Arc;

use airquiz_core::protocol::ErrorCode;
use airquiz_core::{ImageRef, image};
use airquiz_store::Store;
use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};

use super::request::Teacher;
use crate::app::App;
use crate::error::{Failure, Result};

pub(super) fn unsupported() -> Failure {
    Failure::new(ErrorCode::UnsupportedImage, "Use a PNG, JPEG, WebP or GIF image.")
}

/// Recognises the image by its content and writes it to disk. Blocking.
pub(super) fn store_image(store: &Store, bytes: &[u8]) -> Result<ImageRef> {
    let probe = image::probe(bytes).ok_or_else(unsupported)?;
    let id = store.media().save(bytes, probe.extension)?;
    Ok(ImageRef { id, alt: String::new(), width: probe.width, height: probe.height })
}

pub(super) async fn upload(
    State(app): State<Arc<App>>,
    Teacher(user): Teacher,
    bytes: Bytes,
) -> Result<Json<ImageRef>> {
    let store = app.store.clone();
    let image = tokio::task::spawn_blocking(move || store_image(&store, &bytes))
        .await
        .map_err(Failure::internal)??;
    let (id, now) = (image.id.clone(), app.clock.now());
    app.store.write(move |db| db.record_media(&user.id, &id, now)).await?;
    Ok(Json(image))
}

pub(super) async fn serve(State(app): State<Arc<App>>, Path(id): Path<String>) -> Result<Response> {
    let path = app.store.media().path(&id).ok_or_else(Failure::not_found)?;
    let content = tokio::fs::read(path).await.map_err(|_| Failure::not_found())?;
    let mime = mime_guess::from_path(&id).first_or_octet_stream();
    let headers = [
        (header::CONTENT_TYPE, mime.essence_str().to_owned()),
        // The name is the content's hash, so it can never change.
        (header::CACHE_CONTROL, "public, max-age=31536000, immutable".to_owned()),
    ];
    Ok((headers, content).into_response())
}
