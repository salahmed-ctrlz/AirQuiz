//! The AirQuiz server, embedded by both the desktop app and the command line.

use std::net::SocketAddr;
use std::path::PathBuf;

use airquiz_core::protocol::ServerMode;

#[derive(Debug, Clone)]
pub struct Config {
    pub mode: ServerMode,
    pub data_dir: PathBuf,
    /// Local mode: loopback address for the teacher. Hosted mode: public bind address.
    pub listen: SocketAddr,
    /// Hosted mode: the address people use, e.g. `https://quiz.example.org`.
    pub public_url: Option<String>,
    /// Hosted mode: trust `X-Forwarded-For` and `X-Forwarded-Proto` from the proxy.
    pub trust_proxy: bool,
}

/// A running server. Dropping it does not stop it; call `shutdown`.
pub struct RunningServer {
    pub address: SocketAddr,
}

#[derive(Debug, thiserror::Error)]
pub enum StartError {
    #[error("could not open the data folder: {0}")]
    Data(String),
    #[error("could not listen on {0}: {1}")]
    Listen(SocketAddr, std::io::Error),
}

pub async fn start(_config: Config) -> Result<RunningServer, StartError> {
    todo!()
}

impl RunningServer {
    /// Resolves when the teacher chooses Quit or `shutdown` is called.
    pub async fn stopped(&self) {
        todo!()
    }

    pub async fn shutdown(&self) {
        todo!()
    }
}
