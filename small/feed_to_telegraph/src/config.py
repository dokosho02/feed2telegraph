import os
from pathlib import Path
from dotenv import load_dotenv

# load environment variables
load_dotenv()

# base path configuration
BASE_DIR = Path(__file__).parent.parent
DATA_DIR = BASE_DIR / "data"

# ensure the data directory exists
DATA_DIR.mkdir(exist_ok=True)

# get environment variables dynamically
def get_env(key, default=None):
    """Safely read an environment variable"""
    value = os.getenv(key)
    if value is None and default is None:
        raise ValueError(f"Missing required environment variable: {key}")
    return value or default

# core configuration
class Config:
    RSS_URL = get_env("RSS_URL")
    BOT_TOKEN = get_env("TELEGRAM_BOT_TOKEN")
    CHANNEL_ID = get_env("TELEGRAM_CHANNEL")
    HISTORY_FILE = DATA_DIR / "rss_updates.json"

# environment detection
def is_github_actions():
    return os.getenv("GITHUB_ACTIONS") == "true"
