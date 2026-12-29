//! The desktop shell around a stand-in server, for working on the shell alone:
//! `cargo run -p airquiz-desktop --example stand_in`.
//!
//! The page tries what the shell must allow or refuse and prints the results.
//! Set `STAND_IN_BUSY` to `true` or `false` to choose what closing asks.

use std::net::SocketAddr;

use airquiz_desktop::{Backend, Task};
use airquiz_server::{Config, StartError};
use axum::Router;
use axum::http::header;
use axum::response::Html;
use axum::routing::{get, post};

const PAGE: &str = r#"<!doctype html>
<html lang="en"><meta charset="utf-8"><title>AirQuiz stand-in</title>
<body style="font-family: system-ui; padding: 2rem">
<h1>Stand-in teacher page</h1>
<p><a href="https://github.com/salahmed-ctrlz/AirQuiz">External link</a></p>
<p><a href="/export" download>Download a file</a></p>
<p><a href="/teacher" target="_blank">Second window</a></p>
<pre id="log"></pre>
<script>
const report = (line) => {
  document.getElementById('log').textContent += line + '\n';
  return fetch('/report', { method: 'POST', body: line });
};
(async () => {
  await report('page loaded at ' + location.pathname);
  const tauri = window.__TAURI_INTERNALS__;
  for (const command of ['plugin:window|close', 'plugin:window|set_title', 'plugin:window-state|save_window_state']) {
    try {
      await tauri.invoke(command, {});
      await report('IPC ALLOWED: ' + command);
    } catch (error) {
      await report('IPC refused: ' + command + ': ' + error);
    }
  }
  location.href = 'data:text/html,left';
  setTimeout(() => report('still on ' + location.pathname + ' after a blocked navigation'), 500);
})();
</script>
</body></html>"#;

struct StandIn {
    address: SocketAddr,
}

impl Backend for StandIn {
    fn address(&self) -> SocketAddr {
        self.address
    }

    fn busy(&self) -> Option<bool> {
        std::env::var("STAND_IN_BUSY").ok()?.parse().ok()
    }

    fn stopped(&self) -> Task<'_> {
        Box::pin(std::future::pending())
    }

    fn shutdown(&self) -> Task<'_> {
        Box::pin(async { println!("stand-in: shut down") })
    }
}

async fn start(config: Config) -> Result<StandIn, StartError> {
    let failed = |error| StartError::Listen(config.listen, error);
    let listener = tokio::net::TcpListener::bind(config.listen).await.map_err(failed)?;
    let address = listener.local_addr().map_err(failed)?;
    let routes = Router::new()
        .route("/teacher", get(|| async { Html(PAGE) }))
        .route(
            "/export",
            get(|| async {
                let headers = [
                    (header::CONTENT_TYPE, "text/csv"),
                    (header::CONTENT_DISPOSITION, "attachment; filename=\"airquiz-stand-in.csv\""),
                ];
                (headers, "name,score\n")
            }),
        )
        .route("/report", post(|line: String| async move { println!("page: {line}") }));
    println!("stand-in: serving http://{address} with data in {}", config.data_dir.display());
    tokio::spawn(async move {
        if let Err(error) = axum::serve(listener, routes).await {
            eprintln!("stand-in: {error}");
        }
    });
    Ok(StandIn { address })
}

fn main() {
    airquiz_desktop::run(start);
}
