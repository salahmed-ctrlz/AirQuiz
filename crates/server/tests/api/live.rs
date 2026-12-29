use std::time::Duration;

use serde_json::json;

use crate::common::{Server, Socket};

#[tokio::test]
async fn answers_stay_hidden_until_the_reveal() {
    let server = Server::local().await;
    let class = server.session(json!({"mode": "live", "live_seconds": 30})).await;
    let ada = server.join(&class, "Ada").await;
    let mut socket = server.play(&ada).await;
    let mut projector = Socket::open(&server, "/ws/teach", Some(&server.cookie)).await;
    projector.send(json!({"type": "watch", "session_id": class.id})).await;
    server.act(&class, json!({"action": "start"})).await;

    let open = socket.until("live").await["view"].clone();
    assert_eq!(open["index"], 0);
    assert_eq!(open["question"]["id"], "capital");
    assert_eq!(open["reveal"], json!(null));
    assert_eq!(projector.until("live").await["view"]["reveal"], json!(null));

    let wrong = class.question("capital")["options"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["text"] == "Lyon")
        .unwrap()["id"]
        .clone();
    socket.answer("capital", json!({"type": "choice", "id": wrong}), 1).await;
    socket.until("ack").await;
    // The last change before the close counts.
    socket.answer("capital", class.right_choice(), 2).await;
    socket.until("ack").await;
    assert_eq!(socket.leaked(), None);

    server.act(&class, json!({"action": "live_reveal"})).await;
    let reveal = socket.until("live").await["view"]["reveal"].clone();
    assert_eq!(reveal["your_grade"]["verdict"], "correct");
    assert_eq!(reveal["answered"], 1);

    server.act(&class, json!({"action": "live_leaderboard"})).await;
    let board = socket.until("live").await["view"]["leaderboard"].clone();
    assert_eq!(board[0]["you"], true);
    assert_eq!(board[0]["score"], 2.0);

    server.act(&class, json!({"action": "live_next"})).await;
    let next = socket.until("live").await["view"].clone();
    assert_eq!(next["question"]["id"], "round");
    socket.answer("capital", class.right_choice(), 3).await;
    assert_eq!(socket.until("reject").await["reason"], "closed");
}

#[tokio::test]
async fn a_question_closes_by_itself_at_its_deadline() {
    let server = Server::local().await;
    let class = server.session(json!({"mode": "live", "live_seconds": 30})).await;
    let ada = server.join(&class, "Ada").await;
    let mut socket = server.play(&ada).await;
    server.act(&class, json!({"action": "start"})).await;
    socket.until("live").await;

    server.running.advance_clock(Duration::from_secs(34));
    assert_eq!(socket.until("live").await["view"]["phase"], "revealed");
}
