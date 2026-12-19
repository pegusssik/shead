use clap::{Args, Parser};
use std::path::PathBuf;

pub const DEFAULT_AGENT: &str = concat!("shead/", env!("CARGO_PKG_VERSION"));

/// Explore security headers with shead utility
#[derive(Parser, Debug)]
pub struct Cli {
    #[command(flatten)]
    pub target: Target,

    /// Serialize data into JSON
    #[arg(short, long)]
    pub json: bool,

    /// Set a timeout for waiting for a response in seconds
    #[arg(short, long, default_value_t = 5.0)]
    pub timeout: f64,

    /// Maximum number of concurrent requests
    #[arg(short, long, default_value_t = 10, value_parser = clap::value_parser!(u16).range(1..=512))]
    pub concurrency: u16,

    /// Set custom user-agent
    #[arg(short = 'A', long = "user-agent", default_value = DEFAULT_AGENT)]
    pub agent: String,
}

#[derive(Args, Debug)]
#[group(required = true, multiple = false)]
pub struct Target {
    pub url: Option<String>,

    /// Do scan for URLs in file
    #[arg(short, long)]
    pub file: Option<PathBuf>,
}
