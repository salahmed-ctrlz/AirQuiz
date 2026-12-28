use futures_util::future::join_all;
use serde_json::json;

use crate::common::Server;

/// A lecture hall behind one address, all pressing at once.
#[tokio::test(flavor = "multi_thread")]
async fn two_hundred_people_join_and_answer_at_once() {
    let server = Server::local().await;
    let class = server.session(json!({"capacity": 200})).await;
    let names: Vec<String> = (0..200).map(|n| format!("Student {n}")).collect();
    let joined = join_all(names.iter().map(|name| server.join(&class, name))).await;
    let mut sockets = join_all(joined.iter().map(|one| server.play(one))).await;
    server.act(&class, json!({"action": "start"})).await;

    join_all(sockets.iter_mut().map(|socket| async move {
        socket.until("paper").await;
        socket.answer("round", json!({"type": "bool", "value": true}), 1).await;
        socket.until("ack").await;
    }))
    .await;

    let report = server.get(&format!("/api/sessions/{}/report", class.id)).await;
    assert_eq!(report["responses"].as_array().unwrap().len(), 200);

    let path = format!("/api/join/{}", class.code);
    let extra = json!({"name": "One too many", "fields": {}});
    let (status, error) = server.call(reqwest::Method::POST, &path, Some(extra)).await;
    assert_eq!((status, error["code"].as_str()), (409, Some("session_full")));
}
