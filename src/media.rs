#![allow(dead_code)]
mod reefer;

use super::working_dir;

use anyhow;
use reefer::Reefer;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone)]
struct Configs {
    cache_directory: PathBuf,
    media_paths: Vec<PathBuf>,
    max_depth: usize,
}

fn create_folders() -> Result<(), anyhow::Error> {
    // Can he build it?
    let bob_the_builder = std::fs::DirBuilder::new();

    // Path buffer we build on.
    let path_buf = working_dir()?.join("ReefData"); // Use this for building.

    // Creates ../ReefData if it doesn't exist.
    if !&path_buf.exists() {
        bob_the_builder.create(&path_buf)?;
    }
    // Creates ../ReefData/Configs.json if it doesn't exist.
    if let mut path_buf_mutated = path_buf.clone().join("Configs")
        && !path_buf_mutated.exists()
    {
        path_buf_mutated.add_extension("json");
        std::fs::File::create(&path_buf_mutated)?;
    }
    // Creates ../ReefData/Cache.json if it doesn't exist.
    if let mut path_buf_mutated = path_buf.clone().join("Cache")
        && !path_buf_mutated.exists()
    {
        path_buf_mutated.add_extension("json");
        std::fs::File::create(&path_buf_mutated)?;
    }
    // Creates ../ReefData/Thumbnails if it doesn't exist.
    if let path_buf_mutated = &path_buf.join("Thumbnails")
        && !path_buf_mutated.exists()
    {
        bob_the_builder.create(path_buf_mutated)?;
    }
    // Yes he can!
    return Ok(());
}

pub struct MediaManager {
    reefer: Reefer,
}

impl MediaManager {
    pub fn new() -> Self {
        Self {
            reefer: Reefer::new(working_dir().unwrap()), // This can panic.
        }
    }
    pub fn initialize(mut self) -> Result<(), anyhow::Error> {
        create_folders()?; // Make sure they exist.
        self.reefer = self.reefer.add_media_path(PathBuf::from(r"D:\Main\Porn"));
        self.reefer.scrape();
        Ok(())
    }
}
