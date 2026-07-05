# 📔 Asset Notebook

A Tauri-based investment journal application for tracking stocks, cryptocurrencies, commodities, and other assets with intelligent search capabilities.

## ✨ Features

- **Add Notes**: Record your investment analysis with asset ticker, date, and detailed opinions
- **Search by Asset**: Find notes by ticker/asset name with optional date range filtering
- **Search by Date**: Browse notes within specific date ranges with optional asset filtering
- **Persistent Storage**: All notes stored locally in JSON format
- **Modern UI**: Clean, responsive interface with dark theme and smooth animations
- **Keyboard Shortcut**: `Ctrl/Cmd + Enter` to quickly save notes

## 🛠️ Tech Stack

- **Frontend**: HTML, CSS, JavaScript
- **Backend**: Rust with Tauri framework
- **Database**: NoSQL (JSON file storage)
- **Data Serialization**: Serde


## 🚀 Getting Started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (latest stable)
- [Node.js](https://nodejs.org/) (for Tauri CLI)
- [Tauri CLI](https://tauri.app/v1/guides/getting-started/prerequisites)

### Installation

1. Clone the repository:
    ```bash
    git clone https://github.com/sahraeeali/note-taking-tauri.git
    cd note-taking-tauri
    ```

2. Install Tauri CLI globally:
    ```bash
    cargo install tauri-cli
    ```

3. Run the application:
    ```bash
    ./run.sh
    ```

    Or manually:

    ```bash
    cargo tauri dev
    ```

## 💾 Data Storage

- Location: `db/notes.json`
- Format: JSON array of note objects
- Structure:
    ```json
    [
      {
        "title": "AAPL",
        "date": "2026-07-05",
        "content": "Strong earnings report, bullish outlook..."
      }
    ]
    ```

## 🔍 Usage
### Adding a Note
1. Navigate to the "Add Note" tab
2. Enter the asset ticker/name (e.g., AAPL, BTC, GOLD)
3. Select the date (defaults to today)
4. Write your analysis
5. Click "Save Note" or use Ctrl/Cmd + Enter

### Searching by Asset
1. Switch to the "Search Asset" tab
2. Type the ticker/name (auto-search as you type)
3. Optionally filter by date range

### Searching by Date Range
1. Switch to the "Search Date Range" tab
2. Select start and end dates
3. Optionally filter by asset title
