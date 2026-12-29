//! Simulated participants, speaking the same protocol as the phone app.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use airquiz_core::model::*;
use airquiz_core::protocol::*;
use anyhow::{Context, Result, bail};
use futures_util::{SinkExt, StreamExt};
use rand::RngExt;
use rand::seq::SliceRandom;
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::header::{HeaderValue, ORIGIN};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

const PATIENCE: Duration = Duration::from_secs(30);

pub struct Phone {
    socket: WebSocketStream<MaybeTlsStream<TcpStream>>,
    seq: u32,
}

impl Phone {
    pub async fn join(
        http: &reqwest::Client,
        base: &str,
        code: &str,
        name: &str,
        fields: BTreeMap<String, String>,
    ) -> Result<Self> {
        let request = JoinRequest { name: name.to_owned(), fields };
        let response = http.post(format!("{base}/api/join/{code}")).json(&request).send().await?;
        let joined: JoinResponse = crate::client::checked(response).await?.json().await?;

        // The server only accepts sockets that come from its own pages.
        let mut request = format!("{}/ws/play", base.replacen("http", "ws", 1)).into_client_request()?;
        request.headers_mut().insert(ORIGIN, HeaderValue::from_str(base)?);
        let (socket, _) = tokio_tungstenite::connect_async(request).await?;
        let mut phone = Self { socket, seq: 0 };
        phone.send(&PlayClientMessage::Hello { token: joined.token }).await?;
        phone.wait_for(|message| matches!(message, PlayServerMessage::Welcome { .. }).then_some(())).await?;
        Ok(phone)
    }

    async fn send(&mut self, message: &PlayClientMessage) -> Result<()> {
        Ok(self.socket.send(Message::text(serde_json::to_string(message)?)).await?)
    }

    async fn wait_for<T>(&mut self, mut pick: impl FnMut(PlayServerMessage) -> Option<T>) -> Result<T> {
        let search = async {
            while let Some(frame) = self.socket.next().await {
                let Message::Text(text) = frame? else { continue };
                let message: PlayServerMessage = serde_json::from_str(&text)?;
                if let PlayServerMessage::Bye { reason } = &message {
                    bail!("the server said goodbye: {reason:?}");
                }
                if let Some(found) = pick(message) {
                    return Ok(found);
                }
            }
            bail!("the connection closed")
        };
        tokio::time::timeout(PATIENCE, search).await.context("no reply in time")?
    }

    pub async fn paper(&mut self) -> Result<Vec<PaperQuestion>> {
        self.wait_for(|message| match message {
            PlayServerMessage::Paper { questions } => Some(questions),
            _ => None,
        })
        .await
    }

    /// Sends an answer and returns how long the server took to confirm it is stored.
    pub async fn answer(&mut self, question_id: &str, answer: Answer) -> Result<Duration> {
        self.seq += 1;
        let seq = self.seq;
        let sent = Instant::now();
        self.send(&PlayClientMessage::Answer {
            question_id: question_id.to_owned(),
            answer: Some(answer),
            seq,
        })
        .await?;
        let refused = self
            .wait_for(|message| match message {
                PlayServerMessage::Ack { seq: acked, .. } if acked == seq => Some(None),
                PlayServerMessage::Reject { seq: rejected, reason, .. } if rejected == seq => {
                    Some(Some(reason))
                }
                _ => None,
            })
            .await?;
        match refused {
            None => Ok(sent.elapsed()),
            Some(reason) => bail!("answer to {question_id} refused: {reason:?}"),
        }
    }

    pub async fn submit(&mut self) -> Result<()> {
        self.send(&PlayClientMessage::Submit).await?;
        self.wait_for(|message| match message {
            PlayServerMessage::State { state, .. } if state.submitted => Some(()),
            _ => None,
        })
        .await
    }
}

/// A plausible answer that knows nothing about the solution.
pub fn guess(question: &PaperQuestion) -> Answer {
    let mut rng = rand::rng();
    let ids = |choices: &[Choice]| choices.iter().map(|choice| choice.id.clone()).collect::<Vec<_>>();
    let mut shuffled = |choices: &[Choice]| {
        let mut ids = ids(choices);
        ids.shuffle(&mut rng);
        ids
    };
    match &question.kind {
        PaperKind::SingleChoice { options } => {
            Answer::Choice { id: shuffled(options).into_iter().next().unwrap_or_default() }
        }
        PaperKind::MultipleChoice { options } => {
            Answer::Choices { ids: shuffled(options).into_iter().take(2).collect() }
        }
        PaperKind::Poll { options, .. } => {
            Answer::Choices { ids: shuffled(options).into_iter().take(1).collect() }
        }
        PaperKind::TrueFalse => Answer::Bool { value: rng.random_bool(0.5) },
        PaperKind::ShortAnswer => Answer::Text { value: "not sure".into() },
        PaperKind::Numeric { .. } => Answer::Number { value: f64::from(rng.random_range(1..100)) },
        PaperKind::Ordering { items } => Answer::Order { ids: shuffled(items) },
        PaperKind::Matching { left, right } => {
            Answer::Pairs { pairs: ids(left).into_iter().zip(shuffled(right)).collect() }
        }
        PaperKind::OpenText { .. } => {
            Answer::Text { value: "Because it has no nucleus, there is more room to carry oxygen.".into() }
        }
    }
}
