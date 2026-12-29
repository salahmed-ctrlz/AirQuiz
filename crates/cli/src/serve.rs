use std::net::SocketAddr;
use std::path::PathBuf;

use airquiz_core::protocol::ServerMode;
use airquiz_server::Config;
use anyhow::Result;
use clap::{Args, ValueEnum};

#[derive(Clone, Copy, ValueEnum)]
pub enum Mode {
    /// One owner, no sign-in on this computer, shared from the teacher page.
    Local,
    /// Teacher accounts, for a server that others can reach.
    Hosted,
}

#[derive(Args)]
pub struct Options {
    #[arg(long, env = "AIRQUIZ_MODE", value_enum, default_value = "hosted")]
    mode: Mode,
    #[arg(long, env = "AIRQUIZ_DATA_DIR", default_value = "data")]
    data_dir: PathBuf,
    #[arg(long, env = "AIRQUIZ_LISTEN", default_value = "127.0.0.1:8080")]
    listen: SocketAddr,
    /// The address people use, e.g. https://quiz.example.org
    #[arg(long, env = "AIRQUIZ_PUBLIC_URL")]
    public_url: Option<String>,
    /// Set only behind a reverse proxy that overwrites X-Forwarded-For.
    #[arg(long, env = "AIRQUIZ_TRUST_PROXY")]
    trust_proxy: bool,
}

pub async fn run(options: Options) -> Result<()> {
    let server = airquiz_server::start(Config {
        mode: match options.mode {
            Mode::Local => ServerMode::Local,
            Mode::Hosted => ServerMode::Hosted,
        },
        data_dir: options.data_dir,
        listen: options.listen,
        public_url: options.public_url.filter(|url| !url.is_empty()),
        trust_proxy: options.trust_proxy,
    })
    .await?;
    println!("Teacher page: http://{}/teacher", server.address);

    tokio::select! {
        () = server.stopped() => {}
        () = stop_signal() => {}
    }
    server.shutdown().await;
    Ok(())
}

/// Ctrl+C, or the signal `docker stop` sends.
async fn stop_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        if let Ok(mut terminate) = signal(SignalKind::terminate()) {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => {}
                _ = terminate.recv() => {}
            }
            return;
        }
    }
    if tokio::signal::ctrl_c().await.is_err() {
        std::future::pending::<()>().await;
    }
}
