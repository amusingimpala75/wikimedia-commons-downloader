WARNING: This was purely vibe-coded. I found it useful, but I cannot
vouch for the accuracy, correctness, or quality of the software. Be warned.

# Wikimedia Commons Downloader

A command-line tool for downloading files or entire categories from Wikimedia Commons.

## Features

- Download individual files from Wikimedia Commons
- Download all files from a category
- Uses the official Wikimedia API to avoid rate limiting
- Respects API rate limits with built-in delays
- Progress tracking for category downloads
- Clean error handling

## Installation

This project is built with Rust and packaged with Nix.

### Using Nix

```bash
# Enter the development shell
nix develop

# Build the project
cargo build --release
```

### Using Cargo

```bash
cargo build --release
```

## Usage

### Download a Single File

```bash
wikimedia-commons-downloader "https://commons.wikimedia.org/wiki/File:Example.jpg"
```

### Download an Entire Category

```bash
wikimedia-commons-downloader "https://commons.wikimedia.org/wiki/Category:Example_images"
```

### Specify Output Directory

```bash
wikimedia-commons-downloader "https://commons.wikimedia.org/wiki/File:Example.jpg" -o /path/to/output
```

## Command-Line Options

```
Usage: wikimedia-commons-downloader [OPTIONS] <URL>

Arguments:
  <URL>  URL to download (file or category from commons.wikimedia.org)

Options:
  -o, --output <OUTPUT>  Output directory for downloaded files [default: downloads]
  -h, --help             Print help
```

## Rate Limiting

The tool includes built-in delays to respect Wikimedia's API:
- 100ms delay between category API pagination requests
- 500ms delay between individual file downloads

This ensures the tool is respectful of the Wikimedia Commons infrastructure and won't trigger rate limiting.

## Examples

```bash
# Download a single image
./target/release/wikimedia-commons-downloader \
  "https://commons.wikimedia.org/wiki/File:Example.jpg"

# Download all images from a category to a specific directory
./target/release/wikimedia-commons-downloader \
  "https://commons.wikimedia.org/wiki/Category:Featured_pictures" \
  -o ./featured_pictures
```

## How It Works

1. **URL Parsing**: The tool parses the input URL to determine if it's a file or category page
2. **API Queries**: 
   - For files: Queries the MediaWiki API's `imageinfo` module to get the download URL
   - For categories: Queries the `categorymembers` module to list all files in the category
3. **Download**: Files are downloaded directly from Wikimedia's CDN
4. **Pagination**: For large categories, the tool automatically handles pagination to download all files

## Technical Details

- Built with Rust for performance and reliability
- Uses `reqwest` for HTTP requests
- Uses `clap` for CLI argument parsing
- Uses `serde` for JSON parsing of API responses
- Handles URL encoding/decoding properly
- Includes proper error handling and user feedback

## License

This is a utility tool for downloading public domain and freely licensed content from Wikimedia Commons. Please respect the licenses of the content you download.
