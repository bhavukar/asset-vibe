use crate::processor::AssetProcessor;
use anyhow::Result;
use console::style;
use notify::{Config, RecommendedWatcher, RecursiveMode, Watcher, EventKind};
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

pub struct AssetWatcher {
    input_dir: PathBuf,
    processor: AssetProcessor,
}

impl AssetWatcher {
    pub fn new(input_dir: PathBuf, processor: AssetProcessor) -> Result<Self> {
        Ok(Self {
            input_dir,
            processor,
        })
    }

    pub fn watch(&mut self) -> Result<()> {
        let (tx, rx) = mpsc::channel();

        let mut watcher = RecommendedWatcher::new(tx, Config::default())?;
        watcher.watch(&self.input_dir, RecursiveMode::Recursive)?;

        let pb = ProgressBar::new_spinner();
        pb.set_style(
            ProgressStyle::with_template("{spinner:.magenta} {msg}")?
                .tick_strings(&["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"]),
        );
        pb.set_message(format!(
            "{} Waiting for changes in {}...",
            style("◈").blue(),
            style(self.input_dir.display()).yellow()
        ));
        pb.enable_steady_tick(Duration::from_millis(100));

        for res in rx {
            match res {
                Ok(event) => {
                    match event.kind {
                        EventKind::Create(_) | EventKind::Modify(_) => {
                            for path in event.paths {
                                if path.is_file() && self.processor.is_supported_image(&path) {
                                    let filename = path.file_name().unwrap().to_str().unwrap();
                                    pb.println(format!(
                                        "{} detected change in {}, vibing it...",
                                        style("☇").green(),
                                        style(filename).cyan()
                                    ));
                                    if let Err(e) = self.processor.process_image(&path) {
                                        eprintln!("Error processing file: {:?}", e);
                                    }
                                    // Refresh configs after change
                                    let _ = crate::codegen::generate_configs(&self.processor.input_dir, &self.processor.output_dir);
                                }
                            }
                        }
                        _ => {}
                    }
                }
                Err(e) => println!("Watch error: {:?}", e),
            }
        }

        Ok(())
    }
}
