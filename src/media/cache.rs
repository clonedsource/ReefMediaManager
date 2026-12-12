use std::sync::RwLock;
use tmdb_client::models::MovieDetails;

pub enum SortType {
    Title,
    Genre,
    Language,
    Release,
}
pub enum SortOrder {
    Ascending,
    Descending,
}
pub enum CachePattern {
    AlphabeticalPattern, // Neither sorting parameter is some() nor search_text is some()
    SortPattern,         // If the sorting parameter is Some(SortType, SortOrder) in MediaManager.
    SearchPattern, // If the search_text is Some(gpui::SharedString) in MediaManager (partial SortPattern equality here, mentally).
}

pub struct Cache {
    mem_size_max: u64,
    mem_size: u64,
    pub cache: RwLock<Vec<MovieDetails>>,
}

impl Cache {
    pub fn new(mem_size_max: u64) -> Self {
        Self {
            mem_size_max: mem_size_max,
            mem_size: 0_u64,
            cache: RwLock::new(Vec::new()),
        }
    }
    pub fn fill(&mut self, )
}
