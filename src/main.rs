mod cli;
mod processor;
mod watcher;
mod codegen;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};
use console::style;
use processor::AssetProcessor;
use watcher::AssetWatcher;

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Build { input, output, base_scale } => {
            println!(
                "{} {} assets from {} to {}...",
                style(" Vibing").magenta().bold(),
                style("building").cyan(),
                style(input.display()).yellow(),
                style(output.display()).yellow()
            );
            
            let processor = AssetProcessor::new(input, output, base_scale)?;
            processor.run_once()?;
            
            println!(
                "{} Done! All assets generated successfully.",
                style("✨").green()
            );
        }
        Commands::Watch { input, output, base_scale } => {
            println!(
                "{} {} watching {}...",
                style(" Vibing").magenta().bold(),
                style("actively").cyan(),
                style(input.display()).yellow()
            );

            let processor = AssetProcessor::new(input.clone(), output, base_scale)?;
            let mut watcher = AssetWatcher::new(input, processor)?;
            
            watcher.watch()?;
        }
    }

    Ok(())
}
