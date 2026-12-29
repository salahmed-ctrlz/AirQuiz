use std::io;
use std::sync::{Arc, Mutex};

use airquiz_core::protocol::ServerMode;
use reqwest::Method;
use serde_json::json;

use crate::common::{Server, Socket, cookie_of, start};

#[tokio::test]
async fn passwordless_sign_in_is_only_for_this_computer() {
    let server = Server::local().await;
    for (name, value) in
        [("host", "attacker.example"), ("x-forwarded-for", "10.0.0.9"), ("forwarded", "for=10.0.0.9")]
    {
        let request = server.request(Method::POST, "/api/auth/local").header(name, value);
        assert_eq!(request.send().await.unwrap().status(), 403, "{name}");
    }
}

#[tokio::test]
async fn other_sites_cannot_write_or_open_sockets() {
    let server = Server::local().await;
    let without_header = server
        .http
        .post(server.url("/api/quizzes"))
        .header("cookie", &server.cookie)
        .json(&json!({}))
        .send()
        .await
        .unwrap();
    assert_eq!(without_header.status(), 403);
    let foreign =
        Socket::try_open(&server, "/ws/teach", "http://attacker.example", Some(&server.cookie)).await;
    assert!(foreign.is_none());
}

#[tokio::test]
async fn participants_cannot_use_teacher_routes() {
    let mut server = Server::local().await;
    let class = server.session(json!({})).await;
    let ada = server.join(&class, "Ada").await;
    server.cookie = format!("airquiz_session={}", ada.token);
    for path in ["/api/sessions", "/api/quizzes", "/api/backup", "/api/network"] {
        assert_eq!(server.call(Method::GET, path, None).await.0, 401, "{path}");
    }
    let detail = format!("/api/sessions/{}", class.id);
    assert_eq!(server.call(Method::GET, &detail, None).await.0, 401);
    let origin = format!("http://{}", server.running.address);
    let socket = Socket::try_open(&server, "/ws/teach", &origin, Some(&server.cookie)).await;
    assert!(socket.is_none());
}

#[tokio::test]
async fn pages_carry_security_headers() {
    let server = Server::local().await;
    for path in ["/", "/j/123456", "/teacher/quizzes"] {
        let response = server.http.get(server.url(path)).send().await.unwrap();
        assert_eq!(response.status(), 200, "{path}");
        let headers = response.headers();
        let policy = headers["content-security-policy"].to_str().unwrap();
        assert!(policy.contains("frame-ancestors 'none'"));
        assert_eq!(headers["x-content-type-options"], "nosniff");
    }
}

#[tokio::test]
async fn guessing_join_codes_is_cut_off() {
    let server = Server::local().await;
    let mut last = 0;
    for _ in 0..61 {
        last = server.call(Method::GET, "/api/join/nope", None).await.0;
    }
    assert_eq!(last, 429);
}

#[tokio::test]
async fn repeated_wrong_passwords_are_throttled() {
    let server = Server::local().await;
    let attempt = json!({"username": "teacher", "password": "wrong password"});
    let mut statuses = Vec::new();
    for _ in 0..9 {
        let (status, _) = server.call(Method::POST, "/api/auth/login", Some(attempt.clone())).await;
        statuses.push(status);
    }
    assert_eq!(statuses[0], 401);
    assert_eq!(statuses[8], 429);
}

#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl io::Write for Log {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[tokio::test]
async fn teachers_on_a_hosted_server_are_isolated() {
    // The setup token only ever appears in the log.
    let log = Log::default();
    let writer = log.clone();
    let subscriber = tracing_subscriber::fmt().with_ansi(false).with_writer(move || writer.clone()).finish();
    let data = tempfile::tempdir().unwrap();
    let running = {
        let _capture = tracing::subscriber::set_default(subscriber);
        start(ServerMode::Hosted, &data).await
    };
    let printed = String::from_utf8(log.0.lock().unwrap().clone()).unwrap();
    let token = printed.split("setup token: ").nth(1).unwrap().split_whitespace().next().unwrap();
    let mut server = Server { running, data, http: reqwest::Client::new(), cookie: String::new() };

    assert_eq!(server.call(Method::POST, "/api/auth/local", None).await.0, 403);
    let setup = json!({"setup_token": token, "username": "admin", "display_name": "Admin",
                       "password": "a long password"});
    let response = server.request(Method::POST, "/api/auth/setup").json(&setup).send().await.unwrap();
    assert_eq!(response.status(), 200);
    let admin = cookie_of(&response);
    server.cookie = admin.clone();
    assert_eq!(server.call(Method::POST, "/api/auth/setup", Some(setup)).await.0, 403);

    let class = server.session(json!({})).await;
    server
        .post(
            "/api/users",
            json!({"username": "bob", "display_name": "Bob", "password": "another password",
                   "role": "teacher"}),
        )
        .await;
    let login = json!({"username": "bob", "password": "another password"});
    let response = server.request(Method::POST, "/api/auth/login").json(&login).send().await.unwrap();
    server.cookie = cookie_of(&response);

    assert_eq!(server.get("/api/quizzes").await, json!([]));
    assert_eq!(server.get("/api/sessions").await, json!([]));
    let quiz = format!("/api/quizzes/{}", class.quiz["id"].as_str().unwrap());
    let session = format!("/api/sessions/{}", class.id);
    for path in [&quiz, &session, &format!("{session}/report")] {
        assert_eq!(server.call(Method::GET, path, None).await.0, 404, "{path}");
    }
    let end = json!({"action": "end"});
    let actions = format!("{session}/actions");
    assert_eq!(server.call(Method::POST, &actions, Some(end)).await.0, 404);
    assert_eq!(server.call(Method::GET, "/api/users", None).await.0, 403);
    assert_eq!(server.call(Method::GET, "/api/backup", None).await.0, 403);

    let mut socket = Socket::open(&server, "/ws/teach", Some(&server.cookie)).await;
    socket.send(json!({"type": "watch", "session_id": class.id})).await;
    socket.until("gone").await;
}
