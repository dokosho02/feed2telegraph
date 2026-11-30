//! Domain errors for each external dependency.

use thiserror::Error;

/// Missing or invalid configuration.
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error(
        "missing required configuration: {0} \
         (GitHub Actions: check repository secrets, local: check .env file or CLI flags)"
    )]
    Missing(String),
}

/// Feed download / parsing failures.
#[derive(Debug, Error)]
pub enum FeedError {
    #[error("failed to download feed {url}: {source}")]
    Download {
        url: String,
        #[source]
        source: reqwest::Error,
    },
    #[error("unexpected HTTP status {status} while downloading {url}")]
    Status { url: String, status: reqwest::StatusCode },
    #[error("failed to parse feed: {0}")]
    Parse(#[from] feed_rs::parser::ParseFeedError),
}
