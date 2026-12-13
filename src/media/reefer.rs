use anyhow::{Error, Result, anyhow, bail};
use rayon::prelude::*;
use std::{fs::ReadDir, path::PathBuf};
use tmdb_client::models::MovieDetails;
use tmdb_client::{apis::configuration::Configuration, *};
use walkdir::WalkDir;
// todo! make this give back a struct called "reefer" which actually queries the media, but gives an Arc/Rc that main.rs can use to grab information.
//

pub struct Reefer {
    cache_directory: PathBuf,
    media_paths: Vec<PathBuf>,
    max_depth: usize,
}

impl Reefer {
    pub fn new(cache_directory: PathBuf) -> Self {
        Self {
            cache_directory: cache_directory,
            media_paths: Vec::new(),
            max_depth: 5,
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
            let walker = WalkDir::new(media_path)
                .min_depth(0)
                .max_depth(self.max_depth)
                .into_iter()
                .filter_entry(|e| {
                    if e.path().is_dir() {
                        return true;
                    }
                    ["mp4", "mkv", "mov"].contains(&e.path().extension().unwrap().to_str().unwrap())
                }); // Expand the list of accepted files later.
            for entry in walker {
                let Ok(_entry) = entry else {
                    continue;
                };
                //println!("file name is: {:?}", entry.path());
            }
        }
    }
}
