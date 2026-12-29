use adblock::lists::{FilterSet, ParseOptions};
use adblock::request::Request;
use adblock::Engine;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, RwLock};

/// Встроенные списки фильтров (компилируются в бинарник)
const BUNDLED: &[(&str, &str)] = &[
    ("easylist", include_str!("../filters/easylist.txt")),
    ("easyprivacy", include_str!("../filters/easyprivacy.txt")),
    ("ublock-filters", include_str!("../filters/ublock-filters.txt")),
    ("adguard-russian", include_str!("../filters/adguard-russian.txt")),
];

pub struct Blocker {
    engine: RwLock<Arc<Engine>>,
    enabled: AtomicBool,
    blocked: AtomicU64,
    rules: AtomicU64,
    ready: AtomicBool,
}

impl Blocker {
    pub fn new(enabled: bool) -> Self {
        Self {
            engine: RwLock::new(Arc::new(Engine::new_with_filter_set(FilterSet::new(
                false,
            )))),
            enabled: AtomicBool::new(enabled),
            blocked: AtomicU64::new(0),
            rules: AtomicU64::new(0),
            ready: AtomicBool::new(false),
        }
    }

    pub fn set_enabled(&self, on: bool) {
        self.enabled.store(on, Ordering::Relaxed);
    }

    pub fn swap(&self, e: Engine, rules: u64) {
        *self.engine.write().unwrap() = Arc::new(e);
        self.rules.store(rules, Ordering::Relaxed);
        self.ready.store(true, Ordering::Relaxed);
    }

    pub fn ready(&self) -> bool {
        self.ready.load(Ordering::Relaxed)
    }

    pub fn rules(&self) -> u64 {
        self.rules.load(Ordering::Relaxed)
    }

    pub fn blocked(&self) -> u64 {
        self.blocked.load(Ordering::Relaxed)
    }

    pub fn bump(&self) -> u64 {
        self.blocked.fetch_add(1, Ordering::Relaxed) + 1
    }

    /// Проверка запроса движком фильтров
    pub fn check(&self, url: &str, source: &str, rtype: &str, method: &str) -> bool {
        if !self.enabled.load(Ordering::Relaxed) || !self.ready() {
            return false;
        }
        let engine = self.engine.read().unwrap().clone();
        match Request::new(url, source, rtype, method) {
            Ok(r) => engine.check_network_request(&r).should_block(),
            Err(_) => false,
        }
    }
}

fn count_rules(text: &str) -> u64 {
    text.lines()
        .filter(|l| {
            let t = l.trim_start();
            !t.is_empty() && !t.starts_with('!') && !t.starts_with('[')
        })
        .count() as u64
}

fn fetch_text(url: &str) -> Option<String> {
    let resp = ureq::get(url)
        .timeout(std::time::Duration::from_secs(30))
        .call()
        .ok()?;
    resp.into_string().ok()
}

/// Сборка движка: встроенные списки + сохранённые/загружаемые пользовательские
pub fn build_engine(dir: &Path, custom_urls: &[String]) -> (Engine, u64) {
    let mut fs = FilterSet::new(false);
    let mut count = 0u64;

    for (_, text) in BUNDLED {
        fs.add_filter_list(text.to_string(), ParseOptions::default());
        count += count_rules(text);
    }

    let cdir = dir.join("filters/custom");
    if let Ok(rd) = std::fs::read_dir(&cdir) {
        for e in rd.flatten() {
            if e.path()
                .extension()
                .map(|x| x == "txt")
                .unwrap_or(false)
            {
                if let Ok(txt) = std::fs::read_to_string(e.path()) {
                    fs.add_filter_list(txt.clone(), ParseOptions::default());
                    count += count_rules(&txt);
                }
            }
        }
    }

    if !custom_urls.is_empty() {
        let _ = std::fs::create_dir_all(&cdir);
        for (i, url) in custom_urls.iter().enumerate() {
            if url.trim().is_empty() {
                continue;
            }
            if let Some(txt) = fetch_text(url.trim()) {
                let name = format!("custom-{}.txt", i);
                let _ = std::fs::write(cdir.join(&name), &txt);
                fs.add_filter_list(txt.clone(), ParseOptions::default());
                count += count_rules(&txt);
            }
        }
    }

    (Engine::new_with_filter_set(fs), count)
}

/// Определение типа ресурса по расширению пути (для plain HTTP)
pub fn infer_type(path: &str) -> &'static str {
    let p = path.to_lowercase();
    if p.ends_with(".js") {
        "script"
    } else if p.ends_with(".css") {
        "stylesheet"
    } else if p.ends_with(".png")
        || p.ends_with(".jpg")
        || p.ends_with(".jpeg")
        || p.ends_with(".gif")
        || p.ends_with(".webp")
        || p.ends_with(".svg")
        || p.ends_with(".ico")
    {
        "image"
    } else if p.ends_with(".woff")
        || p.ends_with(".woff2")
        || p.ends_with(".ttf")
        || p.ends_with(".otf")
        || p.ends_with(".eot")
    {
        "font"
    } else if p.ends_with(".mp4")
        || p.ends_with(".webm")
        || p.ends_with(".m3u8")
        || p.ends_with(".mp3")
    {
        "media"
    } else {
        "other"
    }
}
