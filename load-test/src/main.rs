use std::collections::HashMap;

use anyhow::{Context, Result};
use clap::Parser;
use futures::stream::{FuturesUnordered, StreamExt};

#[derive(Parser, Debug)]
#[command(name = "upstream-tester")]
#[command(about = "Stress test upstream-server concurrency limits", long_about = None)]
struct Args {
    /// URL, e.g. http://127.0.0.1:3000/flight_schedule.csv
    #[arg(long, default_value = "http://127.0.0.1:3000/flight_schedule.csv")]
    url: String,

    /// Total number of concurrent requests to fire
    #[arg(long, default_value_t = 12)]
    total: usize,

    /// Request timeout seconds
    #[arg(long, default_value_t = 60)]
    timeout_secs: u64,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    let url = args.url;
    println!("Spawning {} concurrent requests...", args.total);

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(args.timeout_secs))
        .build()
        .context("build reqwest client")?;

    let mut futures = FuturesUnordered::new();
    for _ in 0..args.total {
        let client = client.clone();
        let url = url.clone();
        futures.push(async move {
            match client.get(&url).send().await {
                Ok(resp) => resp.status().as_u16(),
                Err(err) => {
                    eprintln!("error sending request: {err}");
                    0
                }
            }
        });
    }

    let mut status_counts = HashMap::new();
    while let Some(code) = futures.next().await {
        *status_counts.entry(code).or_insert(0) += 1;
    }

    println!("statuses observed: {:?}", status_counts);
    Ok(())
}
