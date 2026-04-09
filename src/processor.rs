use anyhow::{Context, Result};
use console::style;
use image::imageops::FilterType;
use indicatif::{ProgressBar, ProgressStyle};
use rayon::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub struct AssetProcessor {
    pub input_dir: PathBuf,
    pub output_dir: PathBuf,
    pub base_scale: f32,
}

impl AssetProcessor {
    pub fn new(input_dir: PathBuf, output_dir: PathBuf, base_scale: f32) -> Result<Self> {
        Ok(Self {
            input_dir,
            output_dir,
            base_scale,
        })
    }

    pub fn run_once(&self) -> Result<()> {
        let entries: Vec<PathBuf> = WalkDir::new(&self.input_dir)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_file() && self.is_supported_image(e.path()))
            .map(|e| e.path().to_path_buf())
            .collect();

        if entries.is_empty() {
            println!("{} No compatible images found.", style("⚠").yellow());
            return Ok(());
        }

        let pb = ProgressBar::new(entries.len() as u64);
        pb.set_style(
            ProgressStyle::with_template(
                "{spinner:.magenta} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({eta}) {msg}",
            )?
            .progress_chars("#>-"),
        );

        entries.par_iter().for_each(|path| {
            let file_name = path.file_name().unwrap().to_str().unwrap();
            pb.set_message(format!("Processing {}", file_name));
            if let Err(e) = self.process_image(path) {
                eprintln!("Error processing {}: {:?}", file_name, e);
            }
            pb.inc(1);
        });

        pb.finish_with_message("Done");
        crate::codegen::generate_configs(&self.input_dir, &self.output_dir)?;

        Ok(())
    }

    pub fn process_image(&self, path: &Path) -> Result<()> {
        let img = image::open(path).context("Failed to open image")?;
        let (width, height) = img.dimensions();
        let stem = path.file_stem().unwrap().to_str().unwrap();
        let extension = path.extension().unwrap().to_str().unwrap();

        // 1. iOS Assets
        let ios_scales = vec![("1x", 1.0), ("@2x", 2.0), ("@3x", 3.0)];
        for (suffix, scale) in ios_scales {
            let target_scale = scale / self.base_scale;
            let tw = (width as f32 * target_scale) as u32;
            let th = (height as f32 * target_scale) as u32;

            let scaled = img.resize(tw, th, FilterType::Lanczos3);
            let ios_path = self.output_dir.join("ios");
            fs::create_dir_all(&ios_path)?;

            let filename = if suffix == "1x" {
                format!("{}.{}", stem, extension)
            } else {
                format!("{}.{}", stem, suffix, extension)
            };
            
            // For production, maybe use XCAsset folder structure instead
            scaled.save(ios_path.join(filename))?;
        }

        // 2. Android Assets
        let android_scales = vec![
            ("mdpi", 1.0),
            ("hdpi", 1.5),
            ("xhdpi", 2.0),
            ("xxhdpi", 3.0),
            ("xxxhdpi", 4.0),
        ];

        for (dpi, scale) in android_scales {
            let target_scale = scale / self.base_scale;
            let tw = (width as f32 * target_scale) as u32;
            let th = (height as f32 * target_scale) as u32;

            let scaled = img.resize(tw, th, FilterType::Lanczos3);
            let android_path = self.output_dir.join("android").join(format!("drawable-{}", dpi));
            fs::create_dir_all(&android_path)?;

            let filename = format!("{}.{}", stem, extension);
            scaled.save(android_path.join(filename))?;
        }

        Ok(())
    }

    pub fn is_supported_image(&self, path: &Path) -> bool {
        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
        ext == "png" || ext == "jpg" || ext == "jpeg"
    }
}
