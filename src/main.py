#!/usr/bin/env python3
import asyncio
import json
import os
import sys
from datetime import datetime
from pathlib import Path
from typing import Dict, List, Optional

import aiohttp
import feedparser
from html_telegraph_poster import TelegraphPoster
from telegram import Bot
from telegram.constants import ParseMode
from tqdm import tqdm

"""
# --- smart path detection ---
def find_project_root(marker: str = ".env") -> Path:
    # automatically locate the project root (based on the .env file
    current = Path(__file__).absolute().parent  # start from the current file location
    max_depth = 10  # prevent infinite loops
    while max_depth > 0:
        if (current / marker).exists():
            return current
        if current.parent == current:  # reached the filesystem root
            break
        current = current.parent
        max_depth -= 1
    raise FileNotFoundError(
        f"Could not locate the project root ({marker} file not found)\n"
        "Please make sure:\n"
        "1. The project root contains a .env file\n"
        "2. Run from the project directory or one of its subdirectories"
    )

# --- initialize global paths ---
try:
    PROJECT_ROOT = find_project_root()
    DATA_DIR = PROJECT_ROOT / "data"
    DATA_DIR.mkdir(exist_ok=True)  # ensure the data directory exists
    HISTORY_FILE = DATA_DIR / "rss_updates.json"
except Exception as e:
    print(f"Initialization failed: {e}", file=sys.stderr)
    sys.exit(1)
"""

import os
import sys
from pathlib import Path

# --- smart path detection (works locally and in CI) ---
def find_project_root() -> Path:
    """Automatically locate the project root"""
    current = Path(__file__).absolute().parent
    max_depth = 10
    while max_depth > 0:
        # check common project marker files
        if (current / ".env").exists() or (current / "pyproject.toml").exists():
            return current
        if current.parent == current:
            break
        current = current.parent
        max_depth -= 1
    
    # GitHub Actions environment fallback
    if 'GITHUB_WORKSPACE' in os.environ:
        return Path(os.environ['GITHUB_WORKSPACE'])
    
    raise FileNotFoundError("Could not locate the project root")

# --- config loader ---
def load_config():
    """Load configuration smartly (local uses .env, CI uses secrets)"""
    is_ci = os.getenv('GITHUB_ACTIONS') == 'true'
    config = {}
    
    if not is_ci:
        # local development: load from .env
        from dotenv import load_dotenv
        env_path = find_project_root() / ".env"
        if env_path.exists():
            load_dotenv(env_path)
        else:
            print("Local notice: .env file not found, trying environment variables")
    
    # generic loading logic
    config.update({
        'rss_url': os.getenv("RSS_URL"),
        'bot_token': os.getenv("TELEGRAM_BOT_TOKEN"),
        'channel_id': os.getenv("TELEGRAM_CHANNEL"),
        'is_ci': is_ci
    })
    
    # validate the required configuration
    if not all(config.values()):
        missing = [k for k, v in config.items() if not v]
        raise ValueError(f"Missing configuration: {missing}\n"
                       "On GitHub Actions check the secrets, for local development check the .env file")
    
    return config

# --- initialization ---
try:
    PROJECT_ROOT = find_project_root()
    DATA_DIR = PROJECT_ROOT / "data"
    DATA_DIR.mkdir(exist_ok=True)
    HISTORY_FILE = DATA_DIR / "rss_updates.json"

    print(f"history file in python file - {HISTORY_FILE}")
    CONFIG = load_config()  # load configuration
except Exception as e:
    print(f"Initialization failed: {e}", file=sys.stderr)
    sys.exit(1)
    
"""
# --- main logic class ---
class RSS2Telegram:
    def __init__(self):
        # load environment variables
        from dotenv import load_dotenv
        load_dotenv(PROJECT_ROOT / ".env")  # load from the root directory

        # validate the required configuration
        self.rss_url = os.getenv("RSS_URL")
        self.bot_token = os.getenv("TELEGRAM_BOT_TOKEN")
        self.channel_id = os.getenv("TELEGRAM_CHANNEL")
        if not all([self.rss_url, self.bot_token, self.channel_id]):
            raise ValueError(
                "Missing required environment variables! Please check:\n"
                "RSS_URL, TELEGRAM_BOT_TOKEN, TELEGRAM_CHANNEL"
            )

        # initialize components
        self.telegraph = TelegraphPoster(use_api=True)
        self.telegraph.create_api_token("RSSBot")
        self.bot = Bot(token=self.bot_token)
        self.session = aiohttp.ClientSession()
        self.history = self._load_history()
"""
# --- main logic class ---
class RSS2Telegram:
    def __init__(self):
        # use the already loaded configuration
        self.rss_url = CONFIG['rss_url']
        self.bot_token = CONFIG['bot_token']
        self.channel_id = CONFIG['channel_id']
        
        # initialize components
        self.telegraph = TelegraphPoster(use_api=True)
        self.telegraph.create_api_token("RSSBot")
        self.bot = Bot(token=self.bot_token)
        self.session = aiohttp.ClientSession()
        self.history = self._load_history()
        
    def _load_history(self) -> Dict[str, dict]:
        """Load processing history"""
        try:
            if HISTORY_FILE.exists():
                with open(HISTORY_FILE, "r", encoding="utf-8") as f:
                    return json.load(f)
            return {}
        except Exception as e:
            print(f"Failed to load history: {e}", file=sys.stderr)
            return {}

    def _save_history(self):
        """Save processing records"""
        try:
            with open(HISTORY_FILE, "w", encoding="utf-8") as f:
                json.dump(self.history, f, indent=2, ensure_ascii=False)
        except Exception as e:
            print(f"Failed to save history: {e}", file=sys.stderr)

    async def _create_telegraph_page(self, entry: dict) -> Optional[str]:
        """Generate the Telegraph page"""
        try:
            content = f"<h1>{entry.get('title', 'Untitled')}</h1>"

            # support different RSS formats
            if entry.get("content"):
                content += entry["content"][0]["value"]
            elif entry.get("description"):
                content += entry["description"]

            # add the original link
            content += f'<p><a href="{entry.get("link", "")}">🔗 Link</a></p>'

            response = self.telegraph.post(
                title=entry.get("title", "RSS content")[:128],  # title length limit
                author="Feed Bot",
                text=content,
            )
            return f"https://telegra.ph/{response['path']}"
        except Exception as e:
            print(f"Failed to create the Telegraph page: {e}", file=sys.stderr)
            return None

    async def _send_to_telegram(self, title: str, link: str, telegraph_url: str):
        """Send a message to the Telegram channel"""
        try:
            message = (
                f"<b>{title}</b>\n\n"
                f"📖 <a href='{telegraph_url}'>Instant View</a>\n"
                f"🔗 <a href='{link}'>Link</a>"
            )

            await self.bot.send_message(
                chat_id=self.channel_id,
                text=message,
                parse_mode=ParseMode.HTML,
                disable_web_page_preview=True,
            )
        except Exception as e:
            print(f"Failed to send the Telegram message: {e}", file=sys.stderr)

    async def fetch_rss(self) -> List[dict]:
        """Fetch and parse the RSS content"""
        try:
            async with self.session.get(self.rss_url) as response:
                if response.status != 200:
                    raise ValueError(f"RSS request failed: HTTP {response.status}")

                content = await response.text()
                feed = feedparser.parse(content)

                if feed.get("bozo_exception"):
                    raise ValueError(f"RSS parse error: {feed.bozo_exception}")

                return [
                    {
                        "id": entry.get("id", entry.get("link", "")),
                        "title": entry.get("title", "Untitled"),
                        "link": entry.get("link", ""),
                        "published": entry.get("published", ""),
                        "content": entry.get("content", []),
                        "description": entry.get("description", ""),
                    }
                    for entry in feed.entries
                ]
        except Exception as e:
            print(f"Failed to fetch the RSS content: {e}", file=sys.stderr)
            return []

    async def process(self):
        """Main processing flow"""
        print(f"Processing RSS: {self.rss_url}")
        entries = await self.fetch_rss()
        if not entries:
            print("No valid content was fetched", file=sys.stderr)
            return

        # filter new entries
        new_entries = [e for e in entries if e["id"] not in self.history]
        if not new_entries:
            print("No new content to process")
            return

        print(f"Found {len(new_entries)} new entries")

        # processing progress bar
        progress = tqdm(new_entries, desc="Progress", unit="entries")
        success_count = 0

        for entry in progress:
            try:
                telegraph_url = await self._create_telegraph_page(entry)
                if not telegraph_url:
                    continue

                await self._send_to_telegram(
                    title=entry["title"],
                    link=entry["link"],
                    telegraph_url=telegraph_url
                )

                # record the processing status
                self.history[entry["id"]] = {
                    "title": entry["title"],
                    "link": entry["link"],
                    "telegraph": telegraph_url,
                    "processed_at": datetime.now().isoformat()
                }
                success_count += 1
            except Exception as e:
                progress.write(f"Failed to process [{entry['title']}]: {e}")

        # save records
        if success_count > 0:
            self._save_history()
            print(f"Processed {success_count}/{len(new_entries)} entries successfully")
        else:
            print("All entries failed", file=sys.stderr)

    async def close(self):
        """Clean up resources"""
        await self.session.close()

# --- main entry point ---
async def main():
    bot = None
    try:
        bot = RSS2Telegram()
        await bot.process()
    except Exception as e:
        print(f"Program crashed: {e}", file=sys.stderr)
        sys.exit(1)
    finally:
        if bot:
            await bot.close()

if __name__ == "__main__":
    asyncio.run(main())
