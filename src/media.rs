#![allow(dead_code)]
// Modules (Cache for caching...)
//mod cache;
mod reefer;

use anyhow::*;

//use cache::Cache;
use reefer::Reefer;

use std::path::PathBuf;

use tmdb_client::models::MovieDetails;

const CACHE_MEM_SIZE_MAX: u64 = 1_000_000_000_u64; //1,000,000,000 bytes. thats 1 GB. Maybe make this into a config later?

pub fn working_dir() -> Result<PathBuf, anyhow::Error> {
    //let path_buf = std::env::current_exe()?.parent().unwrap().to_path_buf(); // Use this for building.
    let path_buf = std::env::current_dir()?; // Use this for debugging.
    return Ok(path_buf);
}

pub struct MediaManager {
    api_key: String,
    reefer: Reefer,
    search_text: Option<gpui::SharedString>, // Used for filtering.
}

impl MediaManager {
    pub fn new(api_key: String) -> Self {
        MediaManager {
            api_key: api_key,
            reefer: Reefer::new(working_dir().unwrap()), // This can panic because working_dir returns a result. I'll care about this later.
            search_text: None,
        }
    }
    pub fn start(&mut self) {
        self.reefer.scrape();
    }
    pub fn request_movie(&self, title: &str) -> Result<MovieDetails, anyhow::Error> {
        // Uncomment this when I implement cache.
        /*
        let cache_reader = self
            .media_cache
            .cache
            .read()
            .map_err(|e| anyhow!(e.to_string()))?;
        // Checks cache, will be faster assumming the cache is oriented correctly.
        if let Some(movie) = cache_reader
            .par_iter() // Holy parallel iterator, using multiple cores like a chad.
            .find_any(|movie| {
                // Awesome conditional amirite?
                return if let Some(movie_title) = movie.title.clone()
                    && movie_title.to_lowercase() == title.to_lowercase()
                {
                    true
                } else {
                    false
                };
            })
        {
            return Ok(movie.clone()); // Returns the MovieDetails.
        }
        drop(cache_reader); // Let the slow work begin!
         */

        self.reefer.request_movie(title) // asks the reefer to surf for the details.
    }
    pub fn search(&mut self, keyword: Option<gpui::SharedString>) {
        // todo! make this search using keyword, also update cache.
        self.search_text = keyword;
    }
}
