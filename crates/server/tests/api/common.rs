use std::net::{Ipv4Addr, SocketAddr};
use std::time::Duration;

use airquiz_core::protocol::ServerMode;
use airquiz_server::{Config, RunningServer};
use futures_util::{SinkExt, StreamExt};
use reqwest::{Method, RequestBuilder};
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::net::TcpStream;
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::{HeaderValue, header};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

/// Generous: only reached when something is broken.
const PATIENCE: Duration = Duration::from_secs(10);

pub async fn start(mode: ServerMode, data: &TempDir) -> RunningServer {
    airquiz_server::start(Config {
        mode,
        data_dir: data.path().to_owned(),
        listen: SocketAddr::from((Ipv4Addr::LOCALHOST, 0)),
        public_url: None,
        trust_proxy: false,
    })
    .await
    .expect("the server starts")
}

pub struct Server {
    pub running: RunningServer,
    pub data: TempDir,
    pub http: reqwest::Client,
    /// The teacher's `name=value` cookie.
    pub cookie: String,
}

impl Server {
    /// A teacher's own computer, already signed in.
    pub async fn local() -> Self {
        let data = tempfile::tempdir().unwrap();
        let running = start(ServerMode::Local, &data).await;
        let mut server = Self { running, data, http: reqwest::Client::new(), cookie: String::new() };
        server.sign_in_locally().await;
        server
    }

    pub async fn sign_in_locally(&mut self) {
        let response = self.request(Method::POST, "/api/auth/local").send().await.unwrap();
        assert_eq!(response.status(), 200);
        self.cookie = cookie_of(&response);
    }

    /// Stops the server and starts it again on the same data.
    pub async fn restart(self) -> Self {
        self.running.shutdown().await;
        let running = start(ServerMode::Local, &self.data).await;
        Self { running, ..self }
    }

    pub fn url(&self, path: &str) -> String {
        format!("http://{}{path}", self.running.address)
    }

    pub fn request(&self, method: Method, path: &str) -> RequestBuilder {
        self.http.request(method, self.url(path)).header("x-airquiz", "1").header("cookie", &self.cookie)
    }

    pub async fn call(&self, method: Method, path: &str, body: Option<Value>) -> (u16, Value) {
        let mut request = self.request(method, path);
        if let Some(body) = body {
            request = request.json(&body);
        }
        let response = request.send().await.unwrap();
        let status = response.status().as_u16();
        (status, response.json().await.unwrap_or(Value::Null))
    }

    async fn expect_ok(&self, method: Method, path: &str, body: Option<Value>) -> Value {
        let (status, value) = self.call(method, path, body).await;
        assert!((200..300).contains(&status), "{path} answered {status}: {value}");
        value
    }

    pub async fn get(&self, path: &str) -> Value {
        self.expect_ok(Method::GET, path, None).await
    }

    pub async fn post(&self, path: &str, body: Value) -> Value {
        self.expect_ok(Method::POST, path, Some(body)).await
    }

    pub async fn quiz(&self) -> Value {
        self.post("/api/quizzes", sample_quiz()).await
    }

    /// Creates a session for a new sample quiz.
    pub async fn session(&self, settings: Value) -> Class {
        let quiz = self.quiz().await;
        let body = json!({"quiz_id": quiz["id"], "settings": settings});
        let session = self.post("/api/sessions", body).await;
        Class { id: text(&session["id"]), code: text(&session["code"]), quiz }
    }

    pub async fn act(&self, class: &Class, action: Value) -> Value {
        self.post(&format!("/api/sessions/{}/actions", class.id), action).await
    }

    pub async fn participant(&self, class: &Class, id: &str, action: Value) {
        self.post(&format!("/api/sessions/{}/participants/{id}/actions", class.id), action).await;
    }

    pub async fn detail(&self, class: &Class) -> Value {
        self.get(&format!("/api/sessions/{}", class.id)).await
    }

    pub async fn join(&self, class: &Class, name: &str) -> Joined {
        let body = json!({"name": name, "fields": {}});
        let joined = self.post(&format!("/api/join/{}", class.code), body).await;
        Joined {
            id: text(&joined["participant_id"]),
            token: text(&joined["token"]),
            pending: joined["pending"].as_bool().unwrap(),
        }
    }

    /// Opens a socket and says hello.
    pub async fn play(&self, joined: &Joined) -> Socket {
        let mut socket = Socket::open(self, "/ws/play", None).await;
        socket.send(json!({"type": "hello", "token": joined.token})).await;
        socket
    }
}

pub fn cookie_of(response: &reqwest::Response) -> String {
    let header = response.headers()["set-cookie"].to_str().unwrap();
    header.split(';').next().unwrap().to_owned()
}

pub fn text(value: &Value) -> String {
    value.as_str().expect("a string").to_owned()
}

pub struct Class {
    pub id: String,
    pub code: String,
    pub quiz: Value,
}

impl Class {
    pub fn question(&self, id: &str) -> &Value {
        let questions = self.quiz["questions"].as_array().unwrap();
        questions.iter().find(|q| q["id"] == id).expect("a question of the quiz")
    }

    /// The right answer to the single choice question.
    pub fn right_choice(&self) -> Value {
        json!({"type": "choice", "id": self.question("capital")["correct"]})
    }
}

pub struct Joined {
    pub id: String,
    pub token: String,
    pub pending: bool,
}

/// Words that may only reach a participant once answers are shown.
pub const SECRETS: [&str; 3] = ["secretaccepted", "secretexplanation", "secretguidance"];

fn sample_quiz() -> Value {
    json!({
        "id": "",
        "title": "Geography",
        "questions": [
            {
                "id": "capital", "type": "single_choice", "prompt": "Capital of France", "points": 2,
                "explanation": "secretexplanation",
                "options": [{"id": "a", "text": "Paris"}, {"id": "b", "text": "Lyon"}],
                "correct": "a"
            },
            {"id": "round", "type": "true_false", "prompt": "The Earth is round", "points": 1,
             "correct": true},
            {"id": "river", "type": "short_answer", "prompt": "Name it", "points": 1,
             "accepted": ["secretaccepted"]},
            {"id": "essay", "type": "open_text", "prompt": "Why", "points": 4, "max_chars": 500,
             "guidance": "secretguidance"}
        ]
    })
}

pub struct Socket {
    stream: WebSocketStream<MaybeTlsStream<TcpStream>>,
    /// Every frame received, as sent, for checking that nothing leaked.
    pub received: Vec<String>,
}

impl Socket {
    pub async fn open(server: &Server, path: &str, cookie: Option<&str>) -> Self {
        let origin = format!("http://{}", server.running.address);
        Self::try_open(server, path, &origin, cookie).await.expect("the socket opens")
    }

    pub async fn try_open(server: &Server, path: &str, origin: &str, cookie: Option<&str>) -> Option<Self> {
        let mut request = format!("ws://{}{path}", server.running.address).into_client_request().unwrap();
        let headers = request.headers_mut();
        headers.insert(header::ORIGIN, HeaderValue::from_str(origin).unwrap());
        if let Some(cookie) = cookie {
            headers.insert(header::COOKIE, HeaderValue::from_str(cookie).unwrap());
        }
        let (stream, _) = tokio_tungstenite::connect_async(request).await.ok()?;
        Some(Self { stream, received: Vec::new() })
    }

    pub async fn send(&mut self, message: Value) {
        self.stream.send(Message::text(message.to_string())).await.unwrap();
    }

    pub async fn answer(&mut self, question: &str, answer: Value, seq: u32) {
        let message = json!({"type": "answer", "question_id": question, "answer": answer, "seq": seq});
        self.send(message).await;
    }

    /// The next message, or `None` once the server has closed the socket.
    pub async fn next(&mut self) -> Option<Value> {
        loop {
            let frame = timeout(PATIENCE, self.stream.next()).await.expect("a message in time");
            match frame {
                Some(Ok(Message::Text(text))) => {
                    self.received.push(text.to_string());
                    return Some(serde_json::from_str(&text).unwrap());
                }
                Some(Ok(Message::Close(_))) | None | Some(Err(_)) => return None,
                Some(Ok(_)) => {}
            }
        }
    }

    /// Skips ahead to the next message of this type.
    pub async fn until(&mut self, kind: &str) -> Value {
        loop {
            let message = self.next().await.unwrap_or_else(|| panic!("closed before {kind}"));
            if message["type"] == kind {
                return message;
            }
        }
    }

    pub fn leaked(&self) -> Option<&String> {
        self.received.iter().find(|frame| SECRETS.iter().any(|secret| frame.contains(secret)))
    }
}
