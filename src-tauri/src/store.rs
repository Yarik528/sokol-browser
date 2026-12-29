use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Clone)]
pub struct Settings {
    pub language: String,
    pub theme: String,
    pub adblock: bool,
    #[serde(default)]
    pub isolation: bool,
    pub search: String,
    pub custom_filter_urls: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: "ru".into(),
            theme: "dark".into(),
            adblock: true,
            isolation: false,
            search: "ddg".into(),
            custom_filter_urls: vec![],
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Bookmark {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub ts: u64,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct HistEntry {
    pub url: String,
    pub title: String,
    pub ts: u64,
}

pub struct Store {
    pub settings: Settings,
    pub bookmarks: Vec<Bookmark>,
    pub history: Vec<HistEntry>,
    dir: PathBuf,
    next_bm: u64,
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn read_json<T: serde::de::DeserializeOwned>(p: &Path, def: T) -> T {
    std::fs::read_to_string(p)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or(def)
}

impl Store {
    pub fn load(dir: &Path) -> Self {
        let settings: Settings = read_json(&dir.join("settings.json"), Settings::default());
        let bookmarks: Vec<Bookmark> = read_json(&dir.join("bookmarks.json"), Vec::new());
        let history: Vec<HistEntry> = read_json(&dir.join("history.json"), Vec::new());
        let next_bm = bookmarks.iter().map(|b| b.id).max().unwrap_or(0) + 1;
        Self {
            settings,
            bookmarks,
            history,
            dir: dir.to_path_buf(),
            next_bm,
        }
    }

    fn write<T: Serialize>(&self, name: &str, val: &T) {
        if let Ok(s) = serde_json::to_string(val) {
            let _ = std::fs::write(self.dir.join(name), s);
        }
    }

    pub fn save_settings(&self) {
        self.write("settings.json", &self.settings);
    }

    pub fn save_bookmarks(&self) {
        self.write("bookmarks.json", &self.bookmarks);
    }

    pub fn save_history(&self) {
        self.write("history.json", &self.history);
    }

    pub fn add_bookmark(&mut self, title: &str, url: &str) {
        if self.bookmarks.iter().any(|b| b.url == url) {
            return;
        }
        let id = self.next_bm;
        self.next_bm += 1;
        self.bookmarks.push(Bookmark {
            id,
            title: title.to_string(),
            url: url.to_string(),
            ts: now(),
        });
        self.save_bookmarks();
    }

    pub fn remove_bookmark(&mut self, id: u64) {
        self.bookmarks.retain(|b| b.id != id);
        self.save_bookmarks();
    }

    pub fn clear_bookmarks(&mut self) {
        self.bookmarks.clear();
        self.next_bm = 1;
        self.save_bookmarks();
    }

    pub fn add_history(&mut self, url: &str, title: &str) {
        self.history.retain(|h| h.url != url);
        self.history.push(HistEntry {
            url: url.to_string(),
            title: title.to_string(),
            ts: now(),
        });
        if self.history.len() > 4000 {
            let cut = self.history.len() - 4000;
            self.history.drain(0..cut);
        }
        self.save_history();
    }

    pub fn touch_history_title(&mut self, url: &str, title: &str) {
        if title.is_empty() {
            return;
        }
        if let Some(h) = self.history.iter_mut().rev().find(|h| h.url == url) {
            if h.title != title {
                h.title = title.to_string();
                self.save_history();
            }
        }
    }

    pub fn clear_history(&mut self) {
        self.history.clear();
        self.save_history();
    }

    pub fn search_history(&self, q: &str) -> Vec<HistEntry> {
        let ql = q.to_lowercase();
        self.history
            .iter()
            .rev()
            .filter(|h| {
                ql.is_empty()
                    || h.url.to_lowercase().contains(&ql)
                    || h.title.to_lowercase().contains(&ql)
            })
            .take(200)
            .cloned()
            .collect()
    }
}
