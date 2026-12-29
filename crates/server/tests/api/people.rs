use serde_json::json;

use crate::common::{Server, Socket, text};

#[tokio::test]
async fn a_new_device_waits_for_the_teacher() {
    let server = Server::local().await;
    let class = server.session(json!({})).await;
    let first = server.join(&class, "Ada Lovelace").await;
    let mut old = server.play(&first).await;
    old.until("welcome").await;

    let second = server.join(&class, "  ada   LOVELACE ").await;
    assert!(second.pending);
    assert_eq!(second.id, first.id);
    let mut new = server.play(&second).await;
    new.until("pending").await;
    new.send(json!({"type": "ping"})).await;
    new.until("pong").await;
    assert_eq!(server.detail(&class).await["rejoin_requests"][0]["participant_id"], first.id);

    server.participant(&class, &first.id, json!({"action": "approve_rejoin"})).await;
    new.until("welcome").await;
    assert_eq!(old.until("bye").await["reason"], "replaced");

    let third = server.join(&class, "Ada Lovelace").await;
    let mut intruder = server.play(&third).await;
    intruder.until("pending").await;
    server.participant(&class, &first.id, json!({"action": "deny_rejoin"})).await;
    assert_eq!(intruder.until("bye").await["reason"], "approval_denied");
    // The approved device is untouched.
    new.send(json!({"type": "ping"})).await;
    new.until("pong").await;
}

#[tokio::test]
async fn the_same_token_in_a_second_place_replaces_the_first() {
    let server = Server::local().await;
    let class = server.session(json!({})).await;
    let ada = server.join(&class, "Ada").await;
    let mut first = server.play(&ada).await;
    first.until("welcome").await;
    let mut second = server.play(&ada).await;
    second.until("welcome").await;
    assert_eq!(first.until("bye").await["reason"], "replaced");
    assert_eq!(first.next().await, None);
}

#[tokio::test]
async fn removing_and_renaming_participants() {
    let server = Server::local().await;
    let class = server.session(json!({})).await;
    let ada = server.join(&class, "Ada").await;
    let bob = server.join(&class, "Bob").await;
    let mut socket = server.play(&bob).await;
    socket.until("welcome").await;

    let path = format!("/api/sessions/{}/participants/{}/actions", class.id, ada.id);
    let taken = json!({"action": "rename", "name": "BOB"});
    let (status, error) = server.call(reqwest::Method::POST, &path, Some(taken)).await;
    assert_eq!((status, text(&error["code"]).as_str()), (409, "name_taken"));

    server.participant(&class, &bob.id, json!({"action": "remove"})).await;
    assert_eq!(socket.until("bye").await["reason"], "removed");
    assert_eq!(server.detail(&class).await["rows"].as_array().unwrap().len(), 1);
    // Coming back needs the teacher, whatever the rejoin policy.
    assert!(server.join(&class, "Bob").await.pending);
}

#[tokio::test]
async fn answers_must_fit_the_paper() {
    let server = Server::local().await;
    let class = server.session(json!({"questions_per_participant": 1})).await;
    let ada = server.join(&class, "Ada").await;
    let mut socket = server.play(&ada).await;
    server.act(&class, json!({"action": "start"})).await;
    let paper = socket.until("paper").await;
    let assigned = text(&paper["questions"][0]["id"]);
    let other = ["capital", "round", "river", "essay"].into_iter().find(|id| *id != assigned).unwrap();
    socket.answer(other, json!({"type": "bool", "value": true}), 1).await;
    assert_eq!(socket.until("reject").await["reason"], "invalid");
    socket.answer(&assigned, json!({"type": "order", "ids": ["nonsense"]}), 2).await;
    assert_eq!(socket.until("reject").await["reason"], "invalid");
}

#[tokio::test]
async fn the_teacher_socket_sends_a_snapshot_then_changes() {
    let server = Server::local().await;
    let class = server.session(json!({})).await;
    let mut teacher = Socket::open(&server, "/ws/teach", Some(&server.cookie)).await;
    teacher.send(json!({"type": "watch", "session_id": class.id})).await;
    assert_eq!(teacher.until("snapshot").await["detail"]["rows"], json!([]));

    let ada = server.join(&class, "Ada").await;
    let delta = teacher.until("delta").await;
    assert_eq!(delta["rows"][0]["id"], ada.id);

    teacher.send(json!({"type": "watch", "session_id": "missing"})).await;
    teacher.until("gone").await;
}
