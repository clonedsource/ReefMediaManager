use std::path::PathBuf;
#[allow(unused_imports)]
use tmdb_client::{apis::configuration::Configuration, models::MovieDetails, *};
use walkdir::WalkDir;
// todo! make this give back a struct called "reefer" which actually queries the media, but gives an Arc/Rc that main.rs can use to grab information.
//

pub struct Reefer {
    cache_directory: PathBuf,
    media_paths: Vec<PathBuf>,
    max_depth: usize,
}

impl Reefer {
    pub fn new(cache_directory: PathBuf, media_paths: Option<Vec<PathBuf>>) -> Self {
        Self {
            cache_directory: cache_directory,
            media_paths: media_paths.unwrap_or_else(|| Vec::new()),
            max_depth: 5,
        }
    }
    pub fn add_media_path(mut self, media_path: PathBuf) -> Self {
        self.media_paths.push(media_path);
        self
    }
    pub fn add_media_paths(mut self, media_paths: &Vec<PathBuf>) -> Self {
        for media_path in media_paths.iter() {
            self.media_paths.push(media_path.clone());
        }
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
                // This should be where we do the scraping.
                //println!("file name is: {:?}", entry.path());
            }
        }
    }
}
