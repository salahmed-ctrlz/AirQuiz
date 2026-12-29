//! AirQuiz without a window: for servers, Docker and testing.

mod class;
mod client;
mod demo;
mod load_test;
mod serve;

use std::io::IsTerminal;
use std::path::PathBuf;

use airquiz_store::Store;
use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use tracing_subscriber::EnvFilter;

#[derive(Parser)]
#[command(name = "airquiz-server", version, about = "Live classroom quizzes on your own network")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run the server until Ctrl+C.
    Serve(serve::Options),
    /// Exit with success if a server answers. Used by the Docker health check.
    Health {
        #[arg(long, default_value = "http://127.0.0.1:8080")]
        url: String,
    },
    /// Save the database and images to a zip. Safe while the server runs.
    Backup {
        #[arg(long, env = "AIRQUIZ_DATA_DIR")]
        data_dir: PathBuf,
        file: PathBuf,
    },
    /// Replace all data with a backup. Stop the server first.
    Restore {
        #[arg(long, env = "AIRQUIZ_DATA_DIR")]
        data_dir: PathBuf,
        file: PathBuf,
    },
    /// Fill an empty data folder with invented quizzes, people and results.
    Demo {
        #[arg(long)]
        data_dir: PathBuf,
    },
    /// Simulate a class taking an exam and report how long answers took.
    LoadTest(load_test::Options),
}

#[tokio::main]
async fn main() -> Result<()> {
    let filter = EnvFilter::try_from_env("AIRQUIZ_LOG").unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .with_ansi(std::io::stdout().is_terminal())
        .init();

    match Cli::parse().command {
        Command::Serve(options) => serve::run(options).await,
        Command::Health { url } => client::health(&url).await,
        Command::Backup { data_dir, file } => {
            let store = Store::open(&data_dir).context("could not open the data folder")?;
            store.backup(&file).context("could not write the backup")?;
            println!("Saved {}", file.display());
            Ok(())
        }
        Command::Restore { data_dir, file } => {
            let store = Store::open(&data_dir).context("could not open the data folder")?;
            store.restore(&file).context("could not restore the backup")?;
            println!("Restored {}", file.display());
            Ok(())
        }
        Command::Demo { data_dir } => demo::run(data_dir).await,
        Command::LoadTest(options) => load_test::run(options).await,
    }
}
