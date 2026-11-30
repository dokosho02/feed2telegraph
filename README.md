# feed2telegraph

Deliver RSS feed entries to [telegra.ph](https://telegra.ph) and announce them
on a Telegram channel. Runs hourly on GitHub Actions.

Rewritten from Python to Rust (single static-ish binary, no interpreter / venv
/ dependency sync on every run).

> The early exploration code (`large/`: Kotlin, early Rust/OPML experiments, Python prototype) has been removed from `main`.
> The full archive lives in the `archive/large` branch and the `archive/large-2026-11-30` tag.
> Restore it with `git checkout archive/large -- large/`.

## Features

- [x] RSS / Atom feed → Telegraph page (via [`telegraph-rs`](https://crates.io/crates/telegraph-rs))
- [x] Telegram channel announcement (via [`teloxide`](https://crates.io/crates/teloxide))
- [x] Deduplication through `data/rss_updates.json` (persisted between runs as an artifact)
- [x] CLI with `--dry-run`, `--limit`, `-v`
- [x] Progress bar, entry table, structured logs
- ~~Yahoo Japan News~~

## Usage

```bash
cargo build --release
./target/release/feed2telegraph            # publish everything new
./target/release/feed2telegraph --dry-run  # only list what would be published
./target/release/feed2telegraph --limit 5  # publish at most 5 entries
./target/release/feed2telegraph -v         # debug logging (RUST_LOG also works)
```

Configuration comes from the environment (or a local `.env` file, ignored in CI):

```bash
RSS_URL=https://example.com/feed.xml
TELEGRAM_BOT_TOKEN=your_bot_token
TELEGRAM_CHANNEL=@your_channel      # or a numeric chat id
HISTORY_FILE_PATH=data/rss_updates.json   # optional, this is the default
```

## GitHub Actions

Build and run are separated:

- `.github/workflows/build.yml` — on every push to `main`, `v*` tag, or manual trigger: run tests + release build,
  produces the `feed2telegraph-binary` artifact (kept for 30 days). On tags it also packages
  `feed2telegraph-<version>-x86_64-unknown-linux-gnu.tar.gz` + sha256 and creates a GitHub Release.
- `.github/workflows/feed_bot.yml` — runs hourly: download the history artifact -> resolve the binary ->
  publish new entries -> upload the updated history. Binary source priority:

  1. `feed2telegraph-*-x86_64-unknown-linux-gnu.tar.gz` from the **latest Release** (default path)
  2. If there is no Release, use the most recent successful `feed2telegraph-binary` artifact from `build.yml`
  3. If neither exists, build from source with `cargo build --release --locked`

  The source actually used is written to that run's summary.

## Crates

| crate | purpose |
| --- | --- |
| `feed-rs` | RSS / Atom parsing |
| `telegraph-rs` | telegra.ph API + HTML → Telegraph nodes |
| `teloxide` | Telegram Bot API |
| `clap` | CLI |
| `tracing` + `tracing-subscriber` | structured logging |
| `indicatif` | progress bar |
| `tabled` | entry table |
| `anyhow` / `thiserror` | error handling |

## todos

- [ ] remove unavailable images (2022-09-24)
- [ ] last backup file (2022-09-24)
- [ ] save log to text file (2022-09-24)
- [ ] clean web link?
  - [ ] huxiu
  - [ ] wsj
