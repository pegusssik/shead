mod cli;
mod scanner;

use clap::Parser;
use cli::Cli;
use reqwest::Client;
use scanner::check_url;
use std::time::Duration;
use tokio::task::JoinSet;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args = Cli::parse();

    let source = match (args.target.url, args.target.file) {
        (Some(url), None) => {
            vec![url]
        }
        (None, Some(path)) => {
            let urls = tokio::fs::read_to_string(path).await?;

            let source = urls
                .lines()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(String::from)
                .collect::<Vec<_>>();

            if source.is_empty() {
                anyhow::bail!("URL list is empty.")
            } else {
                source
            }
        }
        _ => anyhow::bail!("..."),
    };

    let client = Client::builder()
        .timeout(Duration::from_secs_f64(args.timeout))
        .build()?;

    let mut handle = JoinSet::new();
    for url in source {
        handle.spawn(check_url(client.clone(), url));
    }

    let mut reports = Vec::new();
    while let Some(res) = handle.join_next().await {
        reports.push(res?);
    }

    if args.json {
        let result = serde_json::to_string_pretty(&reports)?;
        println!("{}", result)
    } else {
        for result in &reports {
            if let Some(err) = &result.error {
                println!(
                    "\n\x1b[33mURL:\x1b[0m {}, {}ms. Err: {}",
                    result.url, result.ms_elapsed, err
                );
            } else {
                println!(
                    "\n\x1b[33mURL:\x1b[0m {}, {} code, {}ms",
                    result.url,
                    result.statuscode.unwrap_or(0),
                    result.ms_elapsed
                );
                for head in &result.headers {
                    if let Some(val) = &head.value {
                        println!("\x1b[32m[OK]\x1b[0m {}: {}", head.name, val);
                    } else {
                        println!("\x1b[31m[MISSING]\x1b[0m {}", head.name);
                    }
                }
            }
        }
    }

    Ok(())
}
