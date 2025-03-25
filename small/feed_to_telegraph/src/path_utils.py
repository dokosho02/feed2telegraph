from pathlib import Path
import os

def find_project_root(marker=".env"):
    try:
        current = Path(__file__).absolute()
        while True:
            if (current / marker).exists():
                return current
            if current.parent == current:
                break
            current = current.parent
        raise FileNotFoundError(
            f"Project root not found (marker file: {marker})\n"
            "Please make sure:\n"
            "1. The project contains a .env file\n"
            "2. Run from the project directory or one of its subdirectories"
        )
    except Exception as e:
        print(f"Path resolution failed: {e}")
        raise

def get_data_dir() -> Path:
    """Get a data directory that works across environments"""
    root = find_project_root()
    data_dir = root / "data"
    data_dir.mkdir(exist_ok=True)
    return data_dir
