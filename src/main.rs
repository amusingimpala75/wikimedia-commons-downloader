use anyhow::{Context, Result};
use clap::Parser;
use reqwest::blocking::Client;
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;
use url::Url;

#[derive(Parser, Debug)]
#[command(name = "wikimedia-commons-downloader")]
#[command(about = "Download files or categories from Wikimedia Commons", long_about = None)]
struct Args {
    /// URL to download (file or category from commons.wikimedia.org)
    #[arg(value_name = "URL")]
    url: String,

    /// Output directory for downloaded files
    #[arg(short, long, default_value = "downloads")]
    output: PathBuf,
}

#[derive(Debug, Deserialize)]
struct ApiResponse {
    query: Option<Query>,
    #[serde(rename = "continue")]
    continue_token: Option<ContinueToken>,
}

#[derive(Debug, Deserialize)]
struct Query {
    pages: Option<HashMap<String, PageInfo>>,
    categorymembers: Option<Vec<CategoryMember>>,
}

#[derive(Debug, Deserialize)]
struct PageInfo {
    imageinfo: Option<Vec<ImageInfo>>,
}

#[derive(Debug, Deserialize)]
struct ContinueToken {
    cmcontinue: Option<String>,
}

#[derive(Debug, Deserialize)]
struct CategoryMember {
    title: String,
    ns: i32, // namespace: 6 = File
}

#[derive(Debug, Deserialize)]
struct ImageInfo {
    url: String,
}

const API_BASE: &str = "https://commons.wikimedia.org/w/api.php";
const USER_AGENT: &str = "WikimediaCommonsDownloader/0.1 (https://github.com/yourproject)";

fn main() -> Result<()> {
    let args = Args::parse();

    // Create output directory
    fs::create_dir_all(&args.output).context("Failed to create output directory")?;

    // Parse the URL
    let url = Url::parse(&args.url).context("Invalid URL")?;
    
    // Verify it's a Wikimedia Commons URL
    if url.domain() != Some("commons.wikimedia.org") {
        anyhow::bail!("URL must be from commons.wikimedia.org");
    }

    // Determine if it's a file or category
    let path = url.path();
    
    if path.starts_with("/wiki/File:") {
        // It's a file
        let filename = extract_page_name(path, "File:");
        println!("Downloading file: {}", filename);
        download_file(&filename, &args.output)?;
    } else if path.starts_with("/wiki/Category:") {
        // It's a category
        let category = extract_page_name(path, "Category:");
        println!("Downloading category: {}", category);
        download_category(&category, &args.output)?;
    } else {
        anyhow::bail!("URL must be a File: or Category: page");
    }

    Ok(())
}

fn extract_page_name(path: &str, prefix: &str) -> String {
    let start = path.find(prefix).unwrap() + prefix.len();
    let name = &path[start..];
    // URL decode
    urlencoding::decode(name).unwrap_or_default().to_string()
}

fn build_url(base: &str, params: &[(&str, &str)]) -> String {
    let query = params
        .iter()
        .map(|(k, v)| format!("{}={}", k, urlencoding::encode(v)))
        .collect::<Vec<_>>()
        .join("&");
    format!("{}?{}", base, query)
}

fn download_file(filename: &str, output_dir: &Path) -> Result<()> {
    let client = Client::builder()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(300))
        .build()?;

    // Query the API for file info
    let file_title = format!("File:{}", filename);
    let params = [
        ("action", "query"),
        ("format", "json"),
        ("prop", "imageinfo"),
        ("iiprop", "url"),
        ("titles", &file_title),
    ];

    let api_url = build_url(API_BASE, &params);

    let response = client
        .get(&api_url)
        .send()
        .context("Failed to query API")?;

    let api_response: ApiResponse = response.json().context("Failed to parse API response")?;

    // Extract the image URL
    let pages = api_response
        .query
        .and_then(|q| q.pages)
        .context("No query results")?;

    let page = pages
        .values()
        .next()
        .context("No page found")?;

    let imageinfo = page
        .imageinfo
        .as_ref()
        .and_then(|ii| ii.first())
        .context("No image info found")?;

    let image_url = &imageinfo.url;

    println!("Found file URL: {}", image_url);

    // Download the file
    let file_response = client
        .get(image_url)
        .send()
        .context("Failed to download file")?;

    // Extract filename from URL
    let download_filename = image_url
        .split('/')
        .last()
        .unwrap_or(filename);

    let output_path = output_dir.join(download_filename);
    
    println!("Saving to: {}", output_path.display());

    let mut file = fs::File::create(&output_path)
        .context(format!("Failed to create file: {}", output_path.display()))?;

    let content = file_response.bytes().context("Failed to read file content")?;
    file.write_all(&content)
        .context("Failed to write file")?;

    println!("✓ Downloaded: {}", download_filename);

    Ok(())
}

fn download_category(category: &str, output_dir: &Path) -> Result<()> {
    let client = Client::builder()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(300))
        .build()?;

    let mut continue_token: Option<String> = None;
    let mut total_files = 0;

    loop {
        // Build query parameters
        let category_title = format!("Category:{}", category);
        let mut params = vec![
            ("action", "query"),
            ("format", "json"),
            ("list", "categorymembers"),
            ("cmtitle", &category_title),
            ("cmtype", "file"),
            ("cmlimit", "50"), // Get 50 files at a time
        ];

        let continue_str;
        if let Some(ref token) = continue_token {
            continue_str = token.clone();
            params.push(("cmcontinue", &continue_str));
        }

        println!("Fetching category members...");

        let api_url = build_url(API_BASE, &params);

        let response = client
            .get(&api_url)
            .send()
            .context("Failed to query category API")?;

        // Add a small delay to be respectful to the API
        std::thread::sleep(Duration::from_millis(100));

        let api_response: ApiResponse = response.json().context("Failed to parse category API response")?;

        let members = api_response
            .query
            .and_then(|q| q.categorymembers)
            .unwrap_or_default();

        if members.is_empty() {
            println!("No more files in category");
            break;
        }

        println!("Found {} files in this batch", members.len());

        for member in &members {
            if member.ns == 6 {
                // namespace 6 = File
                let filename = member.title.strip_prefix("File:").unwrap_or(&member.title);
                println!("\nDownloading: {}", filename);
                
                match download_file(filename, output_dir) {
                    Ok(_) => total_files += 1,
                    Err(e) => eprintln!("Error downloading {}: {}", filename, e),
                }

                // Small delay between downloads
                std::thread::sleep(Duration::from_millis(500));
            }
        }

        // Check if there are more results
        if let Some(continue_data) = api_response.continue_token {
            if let Some(token) = continue_data.cmcontinue {
                continue_token = Some(token);
            } else {
                break;
            }
        } else {
            break;
        }
    }

    println!("\n✓ Downloaded {} files from category '{}'", total_files, category);

    Ok(())
}
