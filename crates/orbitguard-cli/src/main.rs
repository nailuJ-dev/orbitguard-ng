use std::{fs, path::PathBuf};
use anyhow::Context;
use clap::{Parser, Subcommand};
use orbitguard_core::{analyze_conjunction, ConjunctionInput};

#[derive(Debug, Parser)]
#[command(name = "orbitguard", version, about = "Traceable conjunction-analysis reference CLI")]
struct Cli { #[command(subcommand)] command: Command }
#[derive(Debug, Subcommand)]
enum Command { Demo, Analyze { #[arg(long)] input: PathBuf } }

fn main() -> anyhow::Result<()> {
    let input = match Cli::parse().command {
        Command::Demo => ConjunctionInput::example(),
        Command::Analyze { input } => {
            let text = fs::read_to_string(&input).with_context(|| format!("failed to read {}", input.display()))?;
            serde_json::from_str(&text).context("invalid conjunction JSON")?
        }
    };
    println!("{}", serde_json::to_string_pretty(&analyze_conjunction(&input)?)?);
    Ok(())
}
