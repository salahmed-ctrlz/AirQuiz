use std::collections::BTreeMap;
use std::net::{Ipv4Addr, SocketAddr};
use std::time::{Duration, Instant};

use airquiz_core::model::SessionSettings;
use airquiz_core::protocol::{ServerMode, SessionAction};
use airquiz_server::Config;
use anyhow::{Context, Result, ensure};
use clap::Args;
use rand::RngExt;
use tokio::task::JoinSet;

use crate::class::{Phone, guess};
use crate::client::Teacher;
use crate::demo::QUIZZES;

#[derive(Args)]
pub struct Options {
    #[arg(long, default_value_t = 300)]
    students: usize,
    /// Each student waits up to this long before every answer.
    #[arg(long, default_value_t = 3000)]
    think_ms: u64,
}

/// Runs a throw-away server and a full exam against it, all on this computer.
pub async fn run(options: Options) -> Result<()> {
    let data = tempfile::tempdir()?;
    let server = airquiz_server::start(Config {
        mode: ServerMode::Local,
        data_dir: data.path().to_owned(),
        listen: SocketAddr::from((Ipv4Addr::LOCALHOST, 0)),
        public_url: None,
        trust_proxy: false,
    })
    .await?;
    let base = format!("http://{}", server.address);
    let teacher = Teacher::sign_in(base.clone()).await?;
    let (filename, bytes) = QUIZZES[0];
    let quiz = teacher.import(filename, bytes).await?;
    let capacity = u32::try_from(options.students)?;
    let settings = SessionSettings { capacity, ..SessionSettings::default() };
    let session = teacher.open_session(&quiz, "Load test", settings).await?;

    let http = reqwest::Client::new();
    let joining = Instant::now();
    let mut joins = JoinSet::new();
    for number in 0..options.students {
        let (http, base, code) = (http.clone(), base.clone(), session.code.clone());
        joins.spawn(async move {
            Phone::join(&http, &base, &code, &format!("Student {number}"), BTreeMap::new()).await
        });
    }
    let mut phones = Vec::with_capacity(options.students);
    while let Some(phone) = joins.join_next().await {
        phones.push(phone??);
    }
    println!("{} students joined in {:.2?}", phones.len(), joining.elapsed());

    teacher.act(&session, SessionAction::Start).await?;
    let mut exams = JoinSet::new();
    for mut phone in phones {
        let think = options.think_ms;
        exams.spawn(async move {
            let mut times = Vec::new();
            for question in phone.paper().await? {
                let pause = rand::rng().random_range(0..=think);
                tokio::time::sleep(Duration::from_millis(pause)).await;
                times.push(phone.answer(&question.id, guess(&question)).await?);
            }
            phone.submit().await?;
            anyhow::Ok(times)
        });
    }
    let mut times = Vec::new();
    while let Some(exam) = exams.join_next().await {
        times.extend(exam??);
    }
    server.shutdown().await;

    let expected = options.students * quiz.questions.len();
    ensure!(times.len() == expected, "{} of {expected} answers were stored", times.len());
    times.sort_unstable();
    println!("{expected} of {expected} answers stored and confirmed");
    println!(
        "time to confirm: median {:.1?}, 95% under {:.1?}, slowest {:.1?}",
        percentile(&times, 50)?,
        percentile(&times, 95)?,
        percentile(&times, 100)?
    );
    Ok(())
}

fn percentile(sorted: &[Duration], percent: usize) -> Result<Duration> {
    let index = (sorted.len() * percent).div_ceil(100).saturating_sub(1);
    sorted.get(index).copied().context("nothing was measured")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentiles_use_the_nearest_rank() {
        let times: Vec<_> = (1..=100).map(Duration::from_millis).collect();
        assert_eq!(percentile(&times, 50).unwrap(), Duration::from_millis(50));
        assert_eq!(percentile(&times, 95).unwrap(), Duration::from_millis(95));
        assert_eq!(percentile(&times, 100).unwrap(), Duration::from_millis(100));
        assert!(percentile(&[], 50).is_err());
    }
}
