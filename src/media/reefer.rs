use anyhow::{Error, Result, anyhow, bail};
use rayon::prelude::*;
use std::{fs::ReadDir, path::PathBuf};
use tmdb_client::models::MovieDetails;
use tmdb_client::{apis::configuration::Configuration, *};
// todo! make this give back a struct called "reefer" which actually queries the media, but gives an Arc/Rc that main.rs can use to grab information.
//

pub struct Reefer {
    processed_base_directory: PathBuf,
    media_paths: Vec<PathBuf>,
}

impl Reefer {
    pub fn new(processed_base_directory: PathBuf) -> Self {
        Self {
            processed_base_directory: processed_base_directory,
            media_paths: Vec::new(),
        }
    }
    pub fn add_media_path(mut self, media_path: PathBuf) -> Self {
        self.media_paths.push(media_path);
        self
    }
    pub fn add_media_paths(mut self, media_paths: &mut Vec<PathBuf>) -> Self {
        self.media_paths.append(media_paths);
        self
    }

    pub fn scrape(&mut self) {
        // todo! parallel iterator using tmdb.
        // I need a way to do this nested so I can not have to add paths everytime.
        for media_path in self.media_paths.iter() {
            let Ok(reader) = std::fs::read_dir(media_path) else {
                continue;
            };

            for entry in reader {
                let Ok(entry_succ) = entry else {
                    continue;
                };
                if entry_succ.path().is_file() {
                    continue;
                }
            }
        }
    }
    pub fn request_movie(&self, title: &str) -> Result<MovieDetails, anyhow::Error> {
        bail!("Could not find movie of title '{}!'", title);
    }
}
