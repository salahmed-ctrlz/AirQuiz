//! What may happen to a link: the window only ever shows AirQuiz itself.

use tauri::Url;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// Part of the app.
    Stay,
    /// A web or mail address: hand it to the system browser.
    External,
    Block,
}

pub(crate) fn judge(url: &Url, app: &Url) -> Verdict {
    if url.origin() == app.origin() {
        // Also covers `blob:` addresses the app creates for itself.
        return Verdict::Stay;
    }
    match url.scheme() {
        _ if url.as_str() == "about:blank" => Verdict::Stay,
        "http" | "https" | "mailto" => Verdict::External,
        _ => Verdict::Block,
    }
}

/// Opens an external address; anything else is dropped.
pub(crate) fn open_outside(url: &Url, verdict: &Verdict) {
    if *verdict == Verdict::External
        && let Err(error) = open::that_detached(url.as_str())
    {
        tracing::warn!(%url, %error, "could not open the browser");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn verdict(url: &str) -> Verdict {
        let app = Url::parse("http://127.0.0.1:47114").expect("app address");
        judge(&Url::parse(url).expect("test address"), &app)
    }

    #[test]
    fn the_app_stays_in_the_window() {
        assert_eq!(verdict("http://127.0.0.1:47114/teacher/sessions/4?x=1"), Verdict::Stay);
        assert_eq!(verdict("blob:http://127.0.0.1:47114/0b6f"), Verdict::Stay);
        assert_eq!(verdict("about:blank"), Verdict::Stay);
    }

    #[test]
    fn other_sites_open_in_the_browser() {
        for url in [
            "https://github.com/salahmed-ctrlz/AirQuiz",
            "http://192.168.1.20",
            "http://127.0.0.1:8000",
            "http://localhost:47114",
            "http://127.0.0.1.example.com:47114",
            "http://127.0.0.1:47114@example.com/",
            "mailto:someone@example.com",
        ] {
            assert_eq!(verdict(url), Verdict::External, "{url}");
        }
    }

    #[test]
    fn everything_else_is_blocked() {
        for url in [
            "file:///C:/Windows/System32/calc.exe",
            "data:text/html,<script>alert(1)</script>",
            "javascript:alert(1)",
            "ms-settings:network",
            "blob:https://example.com/1",
        ] {
            assert_eq!(verdict(url), Verdict::Block, "{url}");
        }
    }
}
