//! An update check fetches public release metadata only. Never load resources
//! embedded in the notes or use a server-supplied URL to launch the browser.
use chrono::{DateTime, NaiveDate};
use pulldown_cmark::{Event, Parser, Tag, TagEnd};
use semver::Version;
use std::cmp::Ordering;

const LATEST: &str = "https://api.github.com/repos/Jor-Tech/RedactLocal/releases/latest";
pub(super) const RELEASES: &str = "https://github.com/Jor-Tech/RedactLocal/releases";
// The installer version comes from the release tag. Source builds use Cargo.
pub(super) const INSTALLED: &str = match option_env!("REDACTLOCAL_PACKAGE_VERSION") {
    Some(version) => version,
    None => env!("CARGO_PKG_VERSION"),
};

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Problem {
    Unavailable,
    NoStableRelease,
    RateLimit,
    Connection,
    InvalidResponse,
    MissingCurl,
}

#[derive(Debug)]
pub(super) struct Release {
    pub tag: String,
    pub comparison: Ordering,
    pub published: Option<NaiveDate>,
    pub notes: Vec<Note>,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Note {
    Heading(String),
    Bullet(String),
    Paragraph(String),
}

pub(super) fn check() -> Result<Release, Problem> {
    // Match the existing model downloader. Disable curlrc, use a fixed HTTPS
    // endpoint, and request no credentials, redirects or document information.
    let output = crate::platform::command("curl")
        .args([
            "-q",
            "--silent",
            "--proto",
            "=https",
            "--connect-timeout",
            "5",
            "--max-time",
            "15",
            "--max-filesize",
            "1048576",
            "--user-agent",
            "RedactLocal",
            "--header",
            "Accept: application/vnd.github+json",
            "--write-out",
            r"\n%{http_code}",
            LATEST,
        ])
        .output()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                Problem::MissingCurl
            } else {
                Problem::Connection
            }
        })?;
    if !output.status.success() {
        return Err(Problem::Connection);
    }
    let raw = std::str::from_utf8(&output.stdout).map_err(|_| Problem::InvalidResponse)?;
    let (body, status) = raw.rsplit_once('\n').ok_or(Problem::InvalidResponse)?;
    parse(status, body, INSTALLED)
}

fn parse(status: &str, body: &str, installed: &str) -> Result<Release, Problem> {
    use Problem::*;
    match status {
        "200" => {}
        "404" | "401" => return Err(Unavailable),
        "403" | "429" => return Err(RateLimit),
        _ => return Err(Connection),
    }
    let data: serde_json::Value = serde_json::from_str(body).map_err(|_| InvalidResponse)?;
    if data["draft"].as_bool() == Some(true) || data["prerelease"].as_bool() == Some(true) {
        return Err(NoStableRelease);
    }
    let tag = data["tag_name"].as_str().ok_or(InvalidResponse)?;
    let version =
        Version::parse(tag.strip_prefix('v').unwrap_or(tag)).map_err(|_| InvalidResponse)?;
    if !version.pre.is_empty() {
        return Err(NoStableRelease);
    }
    let current = Version::parse(installed).map_err(|_| InvalidResponse)?;
    Ok(Release {
        tag: tag.to_owned(),
        comparison: version.cmp_precedence(&current),
        published: data["published_at"]
            .as_str()
            .and_then(|d| DateTime::parse_from_rfc3339(d).ok())
            .map(|d| d.date_naive()),
        notes: notes(data["body"].as_str().unwrap_or_default()),
    })
}

// Render Markdown as local text blocks. Link labels and image descriptions
// are readable, but HTML, external links and remote images stay inactive.
fn notes(markdown: &str) -> Vec<Note> {
    let mut result = Vec::new();
    let mut text = String::new();
    let mut kind: fn(String) -> Note = Note::Paragraph;
    for event in Parser::new(markdown) {
        match event {
            Event::Text(s) | Event::Code(s) => text.push_str(&s),
            Event::SoftBreak => text.push(' '),
            Event::HardBreak => text.push('\n'),
            Event::Start(Tag::Heading { .. }) => kind = Note::Heading,
            Event::Start(Tag::Item) => kind = Note::Bullet,
            Event::End(
                TagEnd::Heading(_) | TagEnd::Paragraph | TagEnd::Item | TagEnd::CodeBlock,
            )
            | Event::Start(Tag::List(_)) => {
                if !text.trim().is_empty() {
                    result.push(kind(text.trim().to_owned()));
                }
                text.clear();
                kind = Note::Paragraph;
            }
            _ => {}
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn stable_versions_compare_numerically() {
        for (latest, current, expected) in [
            ("v0.1.10", "0.1.9", Ordering::Greater),
            ("0.1.2", "0.1.2+local", Ordering::Equal),
            ("v0.1.1", "0.1.2", Ordering::Less),
            ("v1.0.0", "1.0.0-rc.2", Ordering::Greater),
        ] {
            let body = json!({"tag_name":latest,"body":null}).to_string();
            let release = parse("200", &body, current).unwrap();
            assert_eq!(release.comparison, expected);
            assert!(release.notes.is_empty());
        }
    }

    #[test]
    fn invalid_or_unavailable_data_is_never_reported_as_current() {
        use Problem::*;
        for (status, body, error) in [
            ("404", "{}", Unavailable),
            ("403", "{}", RateLimit),
            ("429", "{}", RateLimit),
            ("503", "{}", Connection),
            ("200", "not JSON", InvalidResponse),
            ("200", r#"{"tag_name":"v1.0.0/../../"}"#, InvalidResponse),
            (
                "200",
                r#"{"tag_name":"v1.0.0","draft":true}"#,
                NoStableRelease,
            ),
            (
                "200",
                r#"{"tag_name":"v1.0.0","prerelease":true}"#,
                NoStableRelease,
            ),
            ("200", r#"{"tag_name":"v1.0.0-beta.1"}"#, NoStableRelease),
        ] {
            assert_eq!(parse(status, body, INSTALLED).unwrap_err(), error);
        }
    }

    #[test]
    fn notes_keep_original_language_without_loading_remote_content() {
        let response = json!({
            "tag_name":"v1.0.0", "published_at":"2026-12-29T15:22:13Z",
            "body":"## Verbeteringen\r\n\r\n- **Sneller** zoeken\r\n- [Lees meer](https://example.org)\r\n\r\nEen `PDF` openen.\n\n![Logo](https://example.org/img)\n\n<!-- invisible -->"
        });
        let release = parse("200", &response.to_string(), INSTALLED).unwrap();
        assert_eq!(release.published.unwrap().to_string(), "2026-12-29");
        assert_eq!(
            release.notes,
            [
                Note::Heading("Verbeteringen".into()),
                Note::Bullet("Sneller zoeken".into()),
                Note::Bullet("Lees meer".into()),
                Note::Paragraph("Een PDF openen.".into()),
                Note::Paragraph("Logo".into()),
            ]
        );
    }
}
