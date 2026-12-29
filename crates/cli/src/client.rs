//! A small AirQuiz client: the teacher's side over HTTP.

use airquiz_core::model::{ImageRef, Quiz, Session, SessionSettings};
use airquiz_core::protocol::{
    AppSettings, CreateSessionRequest, GradeRequest, ImportResult, SessionAction, SessionDetail,
};
use anyhow::{Context, Result, bail};
use reqwest::{Method, Response, header};
use serde::Serialize;
use serde::de::DeserializeOwned;

pub async fn health(url: &str) -> Result<()> {
    checked(reqwest::get(format!("{url}/api/health")).await?).await?;
    Ok(())
}

pub async fn checked(response: Response) -> Result<Response> {
    if response.status().is_success() {
        return Ok(response);
    }
    let (status, path) = (response.status(), response.url().path().to_owned());
    bail!("{path} answered {status}: {}", response.text().await.unwrap_or_default())
}

pub struct Teacher {
    http: reqwest::Client,
    base: String,
    cookie: String,
}

impl Teacher {
    /// Signs in the way the desktop window does. Local mode, same computer only.
    pub async fn sign_in(base: String) -> Result<Self> {
        let http = reqwest::Client::new();
        let response = http.post(format!("{base}/api/auth/local")).header("X-AirQuiz", "1").send().await?;
        let response = checked(response).await?;
        let cookie = response
            .headers()
            .get(header::SET_COOKIE)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.split(';').next())
            .context("no session cookie")?
            .to_owned();
        Ok(Self { http, base, cookie })
    }

    async fn call<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        body: Option<&impl Serialize>,
    ) -> Result<T> {
        let mut request = self
            .http
            .request(method, format!("{}{path}", self.base))
            .header("X-AirQuiz", "1")
            .header(header::COOKIE, &self.cookie);
        if let Some(body) = body {
            request = request.json(body);
        }
        Ok(checked(request.send().await?).await?.json().await?)
    }

    pub async fn import(&self, filename: &str, bytes: &'static [u8]) -> Result<Quiz> {
        let response = self
            .http
            .post(format!("{}/api/quizzes/import?filename={filename}", self.base))
            .header("X-AirQuiz", "1")
            .header(header::COOKIE, &self.cookie)
            .body(bytes)
            .send()
            .await?;
        let result: ImportResult = checked(response).await?.json().await?;
        if let Some(warning) = result.warnings.first() {
            bail!("{filename}: {}", warning.message);
        }
        let quiz = result.quizzes.first().context("the file has no quiz")?;
        self.save(quiz).await
    }

    pub async fn upload(&self, picture: &'static [u8]) -> Result<ImageRef> {
        let request = self
            .http
            .post(format!("{}/api/media", self.base))
            .header("X-AirQuiz", "1")
            .header(header::COOKIE, &self.cookie)
            .body(picture);
        Ok(checked(request.send().await?).await?.json().await?)
    }

    pub async fn update(&self, quiz: &Quiz) -> Result<Quiz> {
        self.call(Method::PUT, &format!("/api/quizzes/{}", quiz.id), Some(quiz)).await
    }

    pub async fn detail(&self, session: &Session) -> Result<SessionDetail> {
        self.call(Method::GET, &format!("/api/sessions/{}", session.id), None::<&()>).await
    }

    pub async fn grade(&self, session: &Session, grade: &GradeRequest) -> Result<()> {
        let path = format!("/api/sessions/{}/grades", session.id);
        let _: serde_json::Value = self.call(Method::PUT, &path, Some(grade)).await?;
        Ok(())
    }

    pub async fn save(&self, quiz: &Quiz) -> Result<Quiz> {
        self.call(Method::POST, "/api/quizzes", Some(quiz)).await
    }

    pub async fn set_organisation(&self, name: &str) -> Result<()> {
        let settings = AppSettings { organisation: name.to_owned(), ..AppSettings::default() };
        let _: serde_json::Value = self.call(Method::PUT, "/api/settings", Some(&settings)).await?;
        Ok(())
    }

    pub async fn open_session(&self, quiz: &Quiz, title: &str, settings: SessionSettings) -> Result<Session> {
        let request =
            CreateSessionRequest { quiz_id: quiz.id.clone(), title: Some(title.to_owned()), settings };
        self.call(Method::POST, "/api/sessions", Some(&request)).await
    }

    pub async fn act(&self, session: &Session, action: SessionAction) -> Result<Session> {
        self.call(Method::POST, &format!("/api/sessions/{}/actions", session.id), Some(&action)).await
    }
}
