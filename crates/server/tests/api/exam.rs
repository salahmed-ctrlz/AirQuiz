use std::time::Duration;

use reqwest::Method;
use serde_json::{Value, json};

use crate::common::{Server, Socket};

#[tokio::test]
async fn an_exam_from_lobby_to_released_results() {
    let server = Server::local().await;
    let class = server.session(json!({"pass_percent": 50})).await;
    let ada = server.join(&class, "Ada").await;
    let mut socket = server.play(&ada).await;
    assert_eq!(socket.until("welcome").await["state"]["status"], "lobby");

    server.act(&class, json!({"action": "start"})).await;
    let paper = socket.until("paper").await;
    assert_eq!(paper["questions"].as_array().unwrap().len(), 4);

    socket.answer("capital", class.right_choice(), 1).await;
    assert_eq!(socket.until("ack").await["seq"], 1);
    socket.answer("essay", json!({"type": "text", "value": "because"}), 2).await;
    socket.until("ack").await;
    socket.send(json!({"type": "submit"})).await;
    assert_eq!(socket.until("state").await["state"]["submitted"], true);

    let ended = server.act(&class, json!({"action": "end"})).await;
    assert_eq!(ended["status"], "ended");
    assert_eq!(socket.until("state").await["state"]["status"], "ended");
    assert_eq!(socket.leaked(), None);

    let grade = json!({"participant_id": ada.id, "question_id": "essay", "points": 3});
    let path = format!("/api/sessions/{}/grades", class.id);
    let (status, marked) = server.call(Method::PUT, &path, Some(grade)).await;
    assert_eq!((status, &marked["grade"]["verdict"]), (200, &json!("partial")));

    server.act(&class, json!({"action": "release"})).await;
    let result = socket.until("results").await["result"].clone();
    assert_eq!(result["points"], 5.0);
    assert_eq!(result["passed"], true);
    assert_eq!(result["items"].as_array().unwrap().len(), 4);
    let report = server.get(&format!("/api/sessions/{}/report", class.id)).await;
    assert_eq!(report["summary"]["participants"], 1);
    for format in ["csv", "xlsx", "html"] {
        let path = format!("/api/sessions/{}/export?format={format}&tz=60", class.id);
        let response = server.request(Method::GET, &path).send().await.unwrap();
        assert_eq!(response.status(), 200, "{format}");
        assert!(!response.bytes().await.unwrap().is_empty());
    }
}

async fn running_exam(server: &Server, settings: Value) -> (crate::common::Class, Socket) {
    let class = server.session(settings).await;
    let joined = server.join(&class, "Ada").await;
    let mut socket = server.play(&joined).await;
    server.act(&class, json!({"action": "start"})).await;
    socket.until("paper").await;
    (class, socket)
}

#[tokio::test]
async fn repeats_are_acknowledged_and_older_answers_are_ignored() {
    let server = Server::local().await;
    let (class, mut socket) = running_exam(&server, json!({})).await;

    // Large, as clients derive it from the time.
    let seq = 3_000_000_000;
    socket.answer("round", json!({"type": "bool", "value": true}), seq).await;
    socket.until("ack").await;
    socket.answer("round", json!({"type": "bool", "value": true}), seq).await;
    assert_eq!(socket.until("ack").await["seq"], seq);
    socket.answer("round", json!({"type": "bool", "value": false}), seq - 1).await;
    assert_eq!(socket.until("ack").await["seq"], seq - 1);

    socket.send(json!({"type": "submit"})).await;
    socket.until("state").await;
    // The acknowledgement was lost and the device sends again after submitting.
    socket.answer("round", json!({"type": "bool", "value": true}), seq).await;
    assert_eq!(socket.until("ack").await["seq"], seq);
    socket.answer("river", json!({"type": "text", "value": "late"}), seq + 1).await;
    assert_eq!(socket.until("reject").await["reason"], "already_submitted");

    let report = server.get(&format!("/api/sessions/{}/report", class.id)).await;
    let responses = report["responses"].as_array().unwrap();
    assert_eq!(responses.len(), 1);
    assert_eq!(responses[0]["answer"]["value"], true);
}

#[tokio::test]
async fn the_server_enforces_the_deadline_with_a_little_grace() {
    let server = Server::local().await;
    let (class, mut socket) = running_exam(&server, json!({"duration_minutes": 1})).await;

    server.running.advance_clock(Duration::from_secs(61));
    socket.answer("round", json!({"type": "bool", "value": true}), 1).await;
    socket.until("ack").await;

    server.running.advance_clock(Duration::from_secs(5));
    socket.answer("round", json!({"type": "bool", "value": false}), 2).await;
    assert_eq!(socket.until("reject").await["reason"], "closed");
    let detail = server.detail(&class).await;
    assert_eq!(detail["session"]["status"], "ended");
    assert_eq!(detail["rows"][0]["status"], "submitted");
}

#[tokio::test]
async fn extra_time_is_personal_and_reopening_keeps_answers() {
    let server = Server::local().await;
    let class = server.session(json!({"duration_minutes": 1})).await;
    let slow = server.join(&class, "Slow").await;
    let quick = server.join(&class, "Quick").await;
    let mut slow_socket = server.play(&slow).await;
    let mut quick_socket = server.play(&quick).await;
    server.act(&class, json!({"action": "start"})).await;
    server.participant(&class, &slow.id, json!({"action": "add_time", "minutes": 5})).await;

    server.running.advance_clock(Duration::from_secs(90));
    slow_socket.answer("round", json!({"type": "bool", "value": true}), 1).await;
    slow_socket.until("ack").await;
    quick_socket.answer("round", json!({"type": "bool", "value": true}), 1).await;
    assert_eq!(quick_socket.until("reject").await["reason"], "closed");
    assert_eq!(server.detail(&class).await["session"]["status"], "running");

    server.act(&class, json!({"action": "end"})).await;
    server.act(&class, json!({"action": "reopen", "minutes": 2})).await;
    quick_socket.until("paper").await;
    quick_socket.answer("round", json!({"type": "bool", "value": false}), 2).await;
    quick_socket.until("ack").await;
    let detail = server.detail(&class).await;
    let answered: u64 =
        detail["rows"].as_array().unwrap().iter().map(|r| r["answered"].as_u64().unwrap()).sum();
    assert_eq!(answered, 2);
}

#[tokio::test]
async fn a_restart_in_the_middle_of_an_exam_loses_nothing() {
    let server = Server::local().await;
    let class = server.session(json!({"duration_minutes": 10})).await;
    let ada = server.join(&class, "Ada").await;
    let mut socket = server.play(&ada).await;
    server.act(&class, json!({"action": "start"})).await;
    let before = socket.until("paper").await;
    socket.answer("capital", class.right_choice(), 1).await;
    socket.until("ack").await;
    assert!(server.running.is_busy());

    let server = server.restart().await;
    assert!(server.running.is_busy());
    let mut socket = server.play(&ada).await;
    let welcome = socket.until("welcome").await;
    assert_eq!(welcome["state"]["status"], "running");
    assert_eq!(welcome["answers"]["capital"], class.right_choice());
    assert_eq!(socket.until("paper").await, before);

    server.running.advance_clock(Duration::from_secs(11 * 60));
    assert_eq!(server.detail(&class).await["session"]["status"], "ended");
    assert!(!server.running.is_busy());
    server.running.shutdown().await;
    // A second shutdown is harmless.
    server.running.shutdown().await;
}
