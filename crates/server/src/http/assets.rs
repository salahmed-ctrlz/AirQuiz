//! The embedded web apps, compressed once and served from memory.

use std::collections::HashMap;
use std::io::Write;
use std::sync::OnceLock;

use axum::body::Bytes;
use axum::http::{HeaderMap, Method, StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use rust_embed::RustEmbed;
use sha2::{Digest, Sha256};

use crate::error::Failure;
use crate::ids::hex;

#[derive(RustEmbed)]
#[folder = "../../apps/web/dist"]
struct Dist;

struct Asset {
    mime: String,
    etag: String,
    plain: Bytes,
    gzip: Option<Bytes>,
    brotli: Option<Bytes>,
}

fn assets() -> &'static HashMap<String, Asset> {
    static ASSETS: OnceLock<HashMap<String, Asset>> = OnceLock::new();
    ASSETS.get_or_init(|| {
        Dist::iter()
            .filter_map(|name| {
                let file = Dist::get(&name)?;
                Some((name.to_string(), prepare(&name, file.data.into_owned())))
            })
            .collect()
    })
}

/// Compresses everything ahead of the first request. Blocking.
pub(crate) fn warm_assets() {
    assets();
}

fn prepare(name: &str, content: Vec<u8>) -> Asset {
    let mime = mime_guess::from_path(name).first_or_octet_stream();
    let text = mime.type_() == mime_guess::mime::TEXT
        || ["javascript", "json", "svg", "manifest+json", "xml", "wasm"].contains(&mime.subtype().as_str())
        || name.ends_with(".svg");
    let smaller = |packed: std::io::Result<Vec<u8>>| {
        packed.ok().filter(|packed| packed.len() < content.len()).map(Bytes::from)
    };
    let (gzip, brotli) =
        if text { (smaller(gzip(&content)), smaller(brotli(&content))) } else { (None, None) };
    Asset {
        mime: mime.essence_str().to_owned(),
        etag: format!("\"{}\"", &hex(&Sha256::digest(&content))[..32]),
        gzip,
        brotli,
        plain: content.into(),
    }
}

fn gzip(content: &[u8]) -> std::io::Result<Vec<u8>> {
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
    encoder.write_all(content)?;
    encoder.finish()
}

fn brotli(content: &[u8]) -> std::io::Result<Vec<u8>> {
    let mut packed = Vec::new();
    let mut writer = brotli::CompressorWriter::new(&mut packed, 4096, 10, 22);
    writer.write_all(content)?;
    drop(writer);
    Ok(packed)
}

/// Which file a path shows.
fn file_for(path: &str) -> &str {
    let path = path.trim_start_matches('/');
    if path.is_empty() || path.starts_with("j/") {
        "index.html"
    } else if path == "teacher" || path.starts_with("teacher/") {
        "teacher.html"
    } else {
        path
    }
}

pub(super) async fn serve(method: Method, uri: Uri, headers: HeaderMap) -> Response {
    let path = uri.path();
    if !matches!(method, Method::GET | Method::HEAD) || path.starts_with("/api/") {
        return Failure::not_found().into_response();
    }
    let name = file_for(path);
    let Some(asset) = assets().get(name) else {
        return Failure::not_found().into_response();
    };
    // Build output under `assets/` carries its content hash in the name.
    let cache = if name.starts_with("assets/") { "public, max-age=31536000, immutable" } else { "no-cache" };
    let fixed = [
        (header::ETAG, asset.etag.clone()),
        (header::CACHE_CONTROL, cache.to_owned()),
        (header::VARY, "accept-encoding".to_owned()),
    ];
    let same = headers.get(header::IF_NONE_MATCH).is_some_and(|seen| seen == &asset.etag);
    if same {
        return (StatusCode::NOT_MODIFIED, fixed).into_response();
    }
    let accepted =
        headers.get(header::ACCEPT_ENCODING).and_then(|value| value.to_str().ok()).unwrap_or_default();
    let accepts =
        |name: &str| accepted.split(',').any(|item| item.split(';').next().is_some_and(|c| c.trim() == name));
    let (encoding, body) = match (&asset.brotli, &asset.gzip) {
        (Some(packed), _) if accepts("br") => (Some("br"), packed),
        (_, Some(packed)) if accepts("gzip") => (Some("gzip"), packed),
        _ => (None, &asset.plain),
    };
    let mime = [(header::CONTENT_TYPE, asset.mime.clone())];
    let mut response = (fixed, mime, body.clone()).into_response();
    if let Some(encoding) = encoding {
        response.headers_mut().insert(header::CONTENT_ENCODING, header::HeaderValue::from_static(encoding));
    }
    response
}
