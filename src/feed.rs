//! Feed download and normalization on top of `feed-rs`.

use anyhow::Context;
use tracing::debug;

use crate::error::FeedError;

/// A single feed entry, normalized for publishing.
#[derive(Debug, Clone)]
pub struct FeedItem {
    /// Stable identifier used for de-duplication: entry id, falling back to link.
    pub id: String,
    pub title: String,
    pub link: String,
    pub published: Option<String>,
    /// Raw HTML body: content, summary or description — whichever exists.
    pub body: String,
}

impl FeedItem {
    /// Full HTML document body handed to telegra.ph.
    /// (`telegraph_rs::html_to_node` turns it into Telegraph nodes.)
    pub fn to_telegraph_html(&self) -> String {
        let mut html = format!(
            "<h1>{}</h1><p><a href=\"{}\">🔗 Link</a></p>",
            escape_html(&self.title),
            escape_html(&self.link),
        );
        html.push_str(&self.body);
        html
    }

    /// Telegraph limits page titles to 128 characters.
    pub fn telegraph_title(&self) -> String {
        self.title.chars().take(128).collect()
    }
}

/// Download `url` and parse it into a list of entries.
pub async fn fetch(http: &reqwest::Client, url: &str) -> Result<Vec<FeedItem>, FeedError> {
    debug!(url, "downloading feed");
    let response = http
        .get(url)
        .send()
        .await
        .map_err(|source| FeedError::Download { url: url.to_string(), source })?;

    if !response.status().is_success() {
        return Err(FeedError::Status { url: url.to_string(), status: response.status() });
    }

    let bytes = response
        .bytes()
        .await
        .map_err(|source| FeedError::Download { url: url.to_string(), source })?;

    let feed = feed_rs::parser::parse(&bytes[..])?;

    let items = feed
        .entries
        .into_iter()
        .map(|entry| {
            let link = entry
                .links
                .first()
                .map(|l| l.href.clone())
                .unwrap_or_default();
            let title = entry
                .title
                .map(|t| t.content)
                .filter(|t| !t.trim().is_empty())
                .unwrap_or_else(|| "Untitled".to_string());
            let body = entry
                .content
                .iter()
                .filter_map(|c| c.body.as_deref())
                .find(|b| !b.trim().is_empty())
                .or_else(|| entry.summary.as_ref().map(|s| s.content.as_str()))
                .unwrap_or("")
                .to_string();
            let id = if entry.id.is_empty() { link.clone() } else { entry.id };

            FeedItem {
                id,
                title,
                link,
                published: entry.published.map(|dt| dt.to_rfc3339()),
                body,
            }
        })
        .collect();

    Ok(items)
}

/// Fetch and parse, translating errors into [`anyhow::Error`] with context.
pub async fn fetch_with_context(http: &reqwest::Client, url: &str) -> anyhow::Result<Vec<FeedItem>> {
    fetch(http, url)
        .await
        .with_context(|| format!("failed to load feed {url}"))
}

/// Escape text interpolated into the HTML handed to `html_to_node`.
fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}
