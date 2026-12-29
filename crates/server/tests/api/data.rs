use reqwest::Method;
use serde_json::{Value, json};

use crate::common::Server;

/// The smallest valid PNG: one transparent pixel.
const PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0x0D, 0x49, 0x48, 0x44, 0x52, 0, 0, 0, 1, 0, 0,
    0, 1, 8, 6, 0, 0, 0, 0x1F, 0x15, 0xC4, 0x89, 0, 0, 0, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0,
    1, 0, 0, 5, 0, 1, 0x0D, 0x0A, 0x2D, 0xB4, 0, 0, 0, 0, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
];

async fn upload(server: &Server, bytes: &[u8]) -> (u16, Value) {
    let request = server.request(Method::POST, "/api/media").body(bytes.to_vec());
    let response = request.send().await.unwrap();
    (response.status().as_u16(), response.json().await.unwrap())
}

#[tokio::test]
async fn images_are_recognised_by_content_and_served_forever() {
    let server = Server::local().await;
    let (status, error) = upload(&server, b"<svg onload=alert(1)>").await;
    assert_eq!((status, error["code"].as_str()), (415, Some("unsupported_image")));

    let (status, image) = upload(&server, PNG).await;
    assert_eq!((status, image["width"].as_u64()), (200, Some(1)));
    let url = server.url(&format!("/media/{}", image["id"].as_str().unwrap()));
    let served = server.http.get(url).send().await.unwrap();
    assert_eq!(served.headers()["content-type"], "image/png");
    assert!(served.headers()["cache-control"].to_str().unwrap().contains("immutable"));
    assert_eq!(served.bytes().await.unwrap().as_ref(), PNG);
}

#[tokio::test]
async fn a_stale_save_conflicts_and_bad_quizzes_list_their_issues() {
    let server = Server::local().await;
    let quiz = server.quiz().await;
    let path = format!("/api/quizzes/{}", quiz["id"].as_str().unwrap());
    assert_eq!(server.call(Method::PUT, &path, Some(quiz.clone())).await.0, 200);
    assert_eq!(server.call(Method::PUT, &path, Some(quiz)).await.0, 409);

    let empty = json!({"id": "", "title": "", "questions": []});
    let (status, error) = server.call(Method::POST, "/api/quizzes", Some(empty)).await;
    assert_eq!((status, error["code"].as_str()), (422, Some("invalid")));
    assert!(!error["issues"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn an_exported_quiz_imports_again() {
    let server = Server::local().await;
    let quiz = server.quiz().await;
    let path = format!("/api/quizzes/{}/export?format=airquiz", quiz["id"].as_str().unwrap());
    let file = server.request(Method::GET, &path).send().await.unwrap();
    assert_eq!(file.status(), 200);
    let bytes = file.bytes().await.unwrap();

    let request =
        server.request(Method::POST, "/api/quizzes/import?filename=geography.airquiz").body(bytes.to_vec());
    let imported: Value = request.send().await.unwrap().json().await.unwrap();
    assert_eq!(imported["quizzes"][0]["questions"].as_array().unwrap().len(), 4);
}

#[tokio::test]
async fn a_backup_brings_deleted_work_back() {
    let mut server = Server::local().await;
    let quiz = server.quiz().await;
    let path = format!("/api/quizzes/{}", quiz["id"].as_str().unwrap());
    let backup = server.request(Method::GET, "/api/backup").send().await.unwrap();
    assert_eq!(backup.status(), 200);
    let zip = backup.bytes().await.unwrap();
    assert_eq!(server.call(Method::DELETE, &path, None).await.0, 204);

    let junk = server.request(Method::POST, "/api/restore").body("junk").send().await.unwrap();
    assert_eq!(junk.status(), 422);
    let restore = server.request(Method::POST, "/api/restore").body(zip.to_vec());
    assert_eq!(restore.send().await.unwrap().status(), 204);
    server.sign_in_locally().await;
    assert_eq!(server.get(&path).await["title"], "Geography");
}
