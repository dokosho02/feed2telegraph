//! Telegram announcements via [`teloxide`].

use anyhow::Context;
use teloxide::prelude::*;
use teloxide::types::{LinkPreviewOptions, ParseMode, Recipient};
use tracing::debug;

/// Sends the "new entry" announcement to a Telegram channel.
pub struct Announcer {
    bot: Bot,
    channel: Recipient,
}

impl Announcer {
    /// `channel` is either `@username` or a numeric chat id.
    pub fn new(bot_token: impl Into<String>, channel: String) -> Announcer {
        let channel = match channel.parse::<i64>() {
            Ok(id) => Recipient::Id(ChatId(id)),
            Err(_) => Recipient::ChannelUsername(channel),
        };
        Announcer { bot: Bot::new(bot_token), channel }
    }

    /// Announce a published entry, mirroring the original HTML message.
    pub async fn announce(
        &self,
        title: &str,
        link: &str,
        telegraph_url: &str,
    ) -> anyhow::Result<()> {
        let text = format!(
            "<b>{}</b>\n🔗 <a href=\"{}\">Link</a>\t\t📖 <a href=\"{}\">Instant View</a>",
            escape_html(title),
            escape_html(link),
            escape_html(telegraph_url),
        );

        debug!(channel = %self.channel, "sending Telegram message");
        self.bot
            .send_message(self.channel.clone(), text)
            .parse_mode(ParseMode::Html)
            .link_preview_options(LinkPreviewOptions {
                is_disabled: true,
                url: None,
                prefer_small_media: false,
                prefer_large_media: false,
                show_above_text: false,
            })
            .await
            .context("Telegram sendMessage failed")?;
        Ok(())
    }
}

fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            other => out.push(other),
        }
    }
    out
}
