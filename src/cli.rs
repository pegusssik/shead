use clap::{Args, Parser};
use std::path::PathBuf;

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
}

#[derive(Args, Debug)]
#[group(required = true, multiple = false)]
pub struct Target {
    pub url: Option<String>,

    /// Do scan for URLs in file
    #[arg(short, long)]
    pub file: Option<PathBuf>,
}
