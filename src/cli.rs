use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "asset-vibe")]
#[command(about = "Vibe check your assets. Optimized scaling for iOS and Android.", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Run a one-time batch process on all images.
    Build {
        /// Input directory containing high-res images (PNG/SVG)
        #[arg(short, long, default_value = "assets/raw")]
        input: PathBuf,

        /// Output directory for scaled assets
        #[arg(short, long, default_value = "assets/scaled")]
        output: PathBuf,

        /// The scale factor of the input images (e.g., 3.0 for @3x, 4.0 for xxxhdpi)
        #[arg(short, long, default_value_t = 3.0)]
        base_scale: f32,
    },

    /// Start a persistent watcher that processes new or modified files instantly.
    Watch {
        /// Input directory to watch
        #[arg(short, long, default_value = "assets/raw")]
        input: PathBuf,

        /// Output directory for scaled assets
        #[arg(short, long, default_value = "assets/scaled")]
        output: PathBuf,

        /// The scale factor of the input images
        #[arg(short, long, default_value_t = 3.0)]
        base_scale: f32,
    },
}
