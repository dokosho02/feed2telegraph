//! feed2telegraph — fetch an RSS feed, publish new entries to telegra.ph and
//! announce them on a Telegram channel.

mod config;
mod error;
mod feed;
mod history;
mod telegram;

use std::time::Duration;

use anyhow::{bail, Context};
use chrono::Local;
use clap::Parser;
use indicatif::{ProgressBar, ProgressStyle};
use tabled::{Table, Tabled};
use telegraph_rs::{html_to_node, Telegraph};
use tracing::{info, warn};
use tracing_subscriber::EnvFilter;

use config::{Cli, Config};
use feed::FeedItem;
use history::{History, HistoryRecord};
use telegram::Announcer;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Local runs read `.env`; GitHub Actions injects secrets as environment
    // variables and has no `.env` file.
    if std::env::var("GITHUB_ACTIONS").ok().as_deref() != Some("true") {
        let _ = dotenvy::dotenv();
    }

    let cli = Cli::parse();
    init_tracing(cli.verbose);
    info!(version = env!("CARGO_PKG_VERSION"), "starting");

    let config = Config::load(&cli).context("invalid configuration")?;
    let mut history = History::load(&cli.history_file);
    info!(history = %cli.history_file.display(), "history file loaded");

    let http = reqwest::Client::builder()
        .user_agent(concat!("feed2telegraph/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(60))
        .build()
        .context("failed to build HTTP client")?;

    let entries = feed::fetch_with_context(&http, &config.rss_url).await?;
    if entries.is_empty() {
        warn!("feed contains no entries");
        return Ok(());
    }
    info!(total = entries.len(), "feed loaded");

    let new_entries: Vec<FeedItem> = entries
        .into_iter()
        .filter(|item| !history.contains(&item.id))
        .take(cli.limit.unwrap_or(usize::MAX))
        .collect();

    if new_entries.is_empty() {
        info!("nothing new to publish");
        return Ok(());
    }
    info!(count = new_entries.len(), "new entries found");
    println!("{}", entries_table(&new_entries));

    if cli.dry_run {
        info!("dry run: nothing was published");
        return Ok(());
    }

    publish(&http, &config, &mut history, new_entries, &cli).await
}

async fn publish(
    http: &reqwest::Client,
    config: &Config,
    history: &mut History,
    new_entries: Vec<FeedItem>,
    cli: &Cli,
) -> anyhow::Result<()> {
    let telegraph = Telegraph::new("FeedBot")
        .author_name("Feed Bot")
        .client(http.clone())
        .create()
        .await
        .context("failed to create telegra.ph API token")?;
    let announcer = Announcer::new(config.bot_token.clone(), config.channel.clone());

    let progress = ProgressBar::new(new_entries.len() as u64).with_style(
        ProgressStyle::with_template("{spinner:.green} [{bar:40.cyan/blue}] {pos}/{len} {msg}")
            .unwrap()
            .progress_chars("=>-"),
    );
    progress.set_message("starting");

    let mut published = 0usize;
    for item in &new_entries {
        progress.set_message(item.title.chars().take(40).collect::<String>());
        match publish_one(&telegraph, &announcer, item).await {
            Ok(telegraph_url) => {
                history.record(
                    item.id.clone(),
                    HistoryRecord {
                        title: item.title.clone(),
                        link: item.link.clone(),
                        telegraph: telegraph_url,
                        processed_at: Local::now().to_rfc3339(),
                    },
                );
                published += 1;
            }
            Err(e) => {
                // Print above the progress bar so it stays readable.
                progress.println(format!("⚠️ failed to process [{}]: {e:#}", item.title));
            }
        }
        progress.inc(1);
    }
    progress.finish_with_message(format!("{published}/{} published", new_entries.len()));

    if published > 0 {
        history
            .save(&cli.history_file)
            .with_context(|| format!("failed to save history to {}", cli.history_file.display()))?;
        info!(published, "history saved");
    }

    if published == 0 {
        bail!("all {} entries failed to publish", new_entries.len());
    }
    if published < new_entries.len() {
        warn!(
            failed = new_entries.len() - published,
            published, "some entries failed and will be retried on the next run"
        );
    }
    info!(published, total = new_entries.len(), "done");
    Ok(())
}

/// Create the Telegraph page and announce it; the page is kept even if the
/// Telegram announcement fails, so the next run does not duplicate it.
async fn publish_one(
    telegraph: &Telegraph,
    announcer: &Announcer,
    item: &FeedItem,
) -> anyhow::Result<String> {
    let content = html_to_node(&item.to_telegraph_html());
    let page = telegraph
        .create_page(&item.telegraph_title(), &content, false)
        .await
        .with_context(|| format!("telegra.ph publish failed for [{}]", item.title))?;
    let telegraph_url = page.url;
    info!(url = %telegraph_url, title = %item.title, "page created");

    if let Err(e) = announcer.announce(&item.title, &item.link, &telegraph_url).await {
        warn!(error = %e, title = %item.title, "Telegram announcement failed (page is kept)");
    }
    Ok(telegraph_url)
}

#[derive(Tabled)]
struct Row {
    #[tabled(rename = "#")]
    index: usize,
    #[tabled(rename = "title")]
    title: String,
    #[tabled(rename = "published")]
    published: String,
    #[tabled(rename = "link")]
    link: String,
}

fn entries_table(entries: &[FeedItem]) -> String {
    let rows: Vec<Row> = entries
        .iter()
        .enumerate()
        .map(|(i, item)| Row {
            index: i + 1,
            title: item.title.chars().take(60).collect(),
            published: item.published.clone().unwrap_or_else(|| "-".into()),
            link: item.link.clone(),
        })
        .collect();
    Table::new(rows).with(tabled::settings::Style::modern()).to_string()
}

fn init_tracing(verbose: u8) {
    let fallback = match verbose {
        0 => "info",
        1 => "debug",
        _ => "trace",
    };
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(fallback));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .with_writer(std::io::stderr)
        .init();
}
