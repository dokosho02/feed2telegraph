//! Configuration: CLI flags override environment variables, which override `.env`.

use clap::Parser;

use crate::error::ConfigError;

/// Deliver RSS feed entries to telegra.ph and announce them on a Telegram channel.
#[derive(Parser, Debug)]
#[command(name = "feed2telegraph", version, about, long_about = None)]
pub struct Cli {
    /// RSS feed URL (env: RSS_URL)
    #[arg(long, env = "RSS_URL")]
    pub rss_url: Option<String>,

    /// Telegram bot token (env: TELEGRAM_BOT_TOKEN)
    #[arg(long, env = "TELEGRAM_BOT_TOKEN")]
    pub bot_token: Option<String>,

    /// Telegram channel id or username (env: TELEGRAM_CHANNEL)
    #[arg(long, env = "TELEGRAM_CHANNEL")]
    pub channel: Option<String>,

    /// History file used to remember already published entries
    /// (env: HISTORY_FILE_PATH)
    #[arg(long, env = "HISTORY_FILE_PATH", default_value = "data/rss_updates.json")]
    pub history_file: std::path::PathBuf,

    /// Only fetch and list new entries, publish nothing
    #[arg(long)]
    pub dry_run: bool,

    /// Process at most N new entries
    #[arg(long)]
    pub limit: Option<usize>,

    /// Increase log verbosity (-v = debug, -vv = trace)
    #[arg(short, long, action = clap::ArgAction::Count)]
    pub verbose: u8,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub rss_url: String,
    pub bot_token: String,
    pub channel: String,
}

impl Config {
    pub fn load(cli: &Cli) -> Result<Config, ConfigError> {
        let mut missing = Vec::new();
        if cli.rss_url.is_none() {
            missing.push("RSS_URL");
        }
        if cli.bot_token.is_none() {
            missing.push("TELEGRAM_BOT_TOKEN");
        }
        if cli.channel.is_none() {
            missing.push("TELEGRAM_CHANNEL");
        }
        if !missing.is_empty() {
            return Err(ConfigError::Missing(missing.join(", ")));
        }

        Ok(Config {
            rss_url: cli.rss_url.clone().expect("checked above"),
            bot_token: cli.bot_token.clone().expect("checked above"),
            channel: cli.channel.clone().expect("checked above"),
        })
    }
}
