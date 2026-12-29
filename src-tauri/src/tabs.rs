use serde::Serialize;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::webview::NewWindowResponse;
use tauri::{AppHandle, Emitter, Manager, WebviewBuilder, WebviewUrl};

/// Высота интерфейса браузера (табы + тулбар) в логических пикселях
pub const CHROME_H: f64 = 88.0;

pub struct Tab {
    pub id: u64,
    pub label: String,
    pub url: String,
    pub title: String,
    pub web: bool,
    pub isolated: bool,
    pub profile: Option<PathBuf>,
    pub src: Arc<Mutex<String>>,
}

pub struct Tabs {
    pub list: Vec<Tab>,
    pub next_id: u64,
    pub active: u64,
}

impl Tabs {
    pub fn new() -> Self {
        Self {
            list: vec![],
            next_id: 0,
            active: 0,
        }
    }
}

#[derive(Clone, Serialize)]
pub struct TabInfo {
    pub id: u64,
    pub label: String,
    pub url: String,
    pub title: String,
    pub web: bool,
    pub isolated: bool,
    pub active: bool,
}

const PAGE_INIT: &str = r#"
(function(){
  var send=function(n,p){try{var i=window.__TAURI_INTERNALS__;if(i&&i.invoke){i.invoke(n,p)}}catch(e){}};
  window.addEventListener('keydown',function(e){
    try{
      var k=(e.key||'').toLowerCase();
      if(e.ctrlKey||e.metaKey){
        if(k==='t'||k==='w'||k==='l'||k==='r'||k==='d'||k==='tab'||k==='+'||k==='-'||k==='='){
          e.preventDefault();send('page_shortcut',{key:k,shift:!!e.shiftKey});
        }
      } else if(k==='f5'){ e.preventDefault(); send('page_shortcut',{key:'f5',shift:false}); }
    }catch(err){}
  },true);
})();
"#;

pub fn init(app: &AppHandle) {
    tab_start_new(app);
    emit_tabs(app);
}

pub fn emit_tabs(app: &AppHandle) {
    let state = app.state::<crate::AppState>();
    let t = state.tabs.lock().unwrap();
    let infos: Vec<TabInfo> = t
        .list
        .iter()
        .map(|tb| TabInfo {
            id: tb.id,
            label: tb.label.clone(),
            url: tb.url.clone(),
            title: tb.title.clone(),
            web: tb.web,
            isolated: tb.isolated,
            active: tb.id == t.active,
        })
        .collect();
    let _ = app.emit("tabs", infos);
}

fn host_of(url: &str) -> String {
    tauri::Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(String::from))
        .unwrap_or_default()
}

/// Каталог-контейнер профиля webview: изолированный (`iso-{id}`) или общий (`shared`).
/// Для изолированного каталога возвращается путь — он удаляется при закрытии вкладки.
fn profile_dir(app: &AppHandle, id: u64, iso: bool) -> Option<PathBuf> {
    let dd = app.path().app_data_dir().ok()?;
    let p = if iso {
        dd.join("profiles").join(format!("iso-{}", id))
    } else {
        dd.join("profiles").join("shared")
    };
    let _ = std::fs::create_dir_all(&p);
    if iso {
        Some(p)
    } else {
        None
    }
}

pub fn resolve_url_input(app: &AppHandle, input: &str) -> String {
    let s = input.trim();
    if s.is_empty() {
        return "https://duckduckgo.com/".into();
    }
    let lower = s.to_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return s.to_string();
    }
    if lower.starts_with("localhost") || lower.parse::<std::net::Ipv4Addr>().is_ok() {
        return format!("http://{}", s);
    }
    let looks_domain = !s.contains(char::is_whitespace)
        && lower.contains('.')
        && s.chars()
            .all(|c| c.is_alphanumeric() || "-._~:/?#[]@!$&'()*+,;=%".contains(c));
    if looks_domain {
        return format!("https://{}", s);
    }
    let engine = {
        let state = app.state::<crate::AppState>();
        let s = state.store.lock().unwrap();
        s.settings.search.clone()
    };
    let q = urlencoding::encode(s);
    match engine.as_str() {
        "google" => format!("https://www.google.com/search?q={}", q),
        "bing" => format!("https://www.bing.com/search?q={}", q),
        "brave" => format!("https://search.brave.com/search?q={}", q),
        "yandex" => format!("https://yandex.ru/search/?text={}", q),
        _ => format!("https://duckduckgo.com/?q={}", q),
    }
}

pub fn tab_new(app: &AppHandle, url: Option<String>) {
    match url {
        Some(u) if !u.trim().is_empty() => {
            let resolved = resolve_url_input(app, u.trim());
            tab_web_new(app, &resolved);
        }
        _ => {
            tab_start_new(app);
            emit_tabs(app);
        }
    }
}

/// Создать вкладку-страницу с webview
pub fn tab_web_new(app: &AppHandle, url: &str) -> u64 {
    let state = app.state::<crate::AppState>();
    let (id, label) = {
        let mut t = state.tabs.lock().unwrap();
        let id = t.next_id;
        t.next_id += 1;
        t.active = id;
        (id, format!("page-{}", id))
    };
    let iso = {
        let s = state.store.lock().unwrap();
        s.settings.isolation
    };
    let pd = profile_dir(app, id, iso);
    let src = Arc::new(Mutex::new(host_of(url)));
    let tab = Tab {
        id,
        label: label.clone(),
        url: url.to_string(),
        title: String::new(),
        web: true,
        isolated: iso,
        profile: pd.clone(),
        src: src.clone(),
    };
    state.tabs.lock().unwrap().list.push(tab);
    spawn_webview(app, &label, url, src, pd);
    emit_tabs(app);
    id
}

/// Создать стартовую вкладку (без webview — интерфейс показывает старт-страницу)
pub fn tab_start_new(app: &AppHandle) -> u64 {
    let state = app.state::<crate::AppState>();
    let mut t = state.tabs.lock().unwrap();
    let id = t.next_id;
    t.next_id += 1;
    let label = format!("page-{}", id);
    t.list.push(Tab {
        id,
        label,
        url: String::new(),
        title: String::new(),
        web: false,
        isolated: false,
        profile: None,
        src: Arc::new(Mutex::new(String::new())),
    });
    t.active = id;
    id
}

pub fn tab_close(app: &AppHandle, label: &str) {
    let state = app.state::<crate::AppState>();
    let mut closed_web: Option<String> = None;
    let mut closed_profile: Option<PathBuf> = None;
    let mut need_start = false;
    {
        let mut t = state.tabs.lock().unwrap();
        if let Some(i) = t.list.iter().position(|x| x.label == label) {
            let tab = t.list.remove(i);
            if t.active == tab.id {
                if t.list.is_empty() {
                    need_start = true;
                } else {
                    let ni = i.min(t.list.len() - 1);
                    t.active = t.list[ni].id;
                }
            }
            if tab.web {
                closed_web = Some(tab.label.clone());
                closed_profile = tab.profile.clone();
            }
        }
    }
    if let Some(l) = closed_web {
        if let Some(wv) = app.get_webview(&l) {
            let _ = wv.close();
        }
    }
    // изолированный контейнер удаляется с диска после закрытия webview
    if let Some(p) = closed_profile {
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(1200));
            let _ = std::fs::remove_dir_all(p);
        });
    }
    if need_start {
        tab_start_new(app);
    }
    emit_tabs(app);
}

pub fn tab_activate(app: &AppHandle, label: &str) {
    {
        let state = app.state::<crate::AppState>();
        let mut t = state.tabs.lock().unwrap();
        if let Some(tab) = t.list.iter().find(|x| x.label == label) {
            t.active = tab.id;
            let labels: Vec<String> = t
                .list
                .iter()
                .filter(|x| x.web && x.label != label)
                .map(|x| x.label.clone())
                .collect();
            for l in labels {
                if let Some(wv) = app.get_webview(&l) {
                    let _ = wv.hide();
                }
            }
        }
    }
    if let Some(wv) = app.get_webview(label) {
        if let Some(win) = app.get_window("main") {
            set_page_bounds(&win, &wv);
        }
        let _ = wv.show();
    }
    emit_tabs(app);
}

pub fn tab_navigate(app: &AppHandle, label: &str, input: &str) {
    let url = resolve_url_input(app, input);
    let state = app.state::<crate::AppState>();
    let kind = {
        let t = state.tabs.lock().unwrap();
        t.list
            .iter()
            .find(|x| x.label == label)
            .map(|x| (x.web, x.src.clone()))
    };
    match kind {
        Some((false, _)) => {
            let tab_id = {
                let t = state.tabs.lock().unwrap();
                t.list
                    .iter()
                    .find(|x| x.label == label)
                    .map(|x| x.id)
                    .unwrap_or(0)
            };
            let iso = {
                let s = state.store.lock().unwrap();
                s.settings.isolation
            };
            let pd = profile_dir(app, tab_id, iso);
            let src = Arc::new(Mutex::new(host_of(&url)));
            {
                let mut t = state.tabs.lock().unwrap();
                if let Some(tab) = t.list.iter_mut().find(|x| x.label == label) {
                    tab.web = true;
                    tab.url = url.clone();
                    tab.src = src.clone();
                    tab.title = String::new();
                    tab.isolated = iso;
                    tab.profile = pd.clone();
                }
            }
            spawn_webview(app, label, &url, src, pd);
        }
        Some((true, _)) => {
            {
                let mut t = state.tabs.lock().unwrap();
                if let Some(tab) = t.list.iter_mut().find(|x| x.label == label) {
                    tab.url = url.clone();
                    tab.src = Arc::new(Mutex::new(host_of(&url)));
                }
            }
            if let Some(wv) = app.get_webview(label) {
                if let Ok(u) = tauri::Url::parse(&url) {
                    let _ = wv.navigate(u);
                }
            }
        }
        None => {}
    }
    emit_tabs(app);
}

pub fn eval_tab(app: &AppHandle, label: &str, js: &str) {
    if let Some(wv) = app.get_webview(label) {
        let _ = wv.eval(js.to_string());
    }
}

pub fn set_title(app: &AppHandle, label: &str, title: &str) {
    {
        let state = app.state::<crate::AppState>();
        let mut t = state.tabs.lock().unwrap();
        if let Some(tab) = t.list.iter_mut().find(|x| x.label == label) {
            tab.title = title.to_string();
            if tab.web {
                let url = tab.url.clone();
                let mut s = state.store.lock().unwrap();
                s.touch_history_title(&url, title);
            }
        }
    }
    let _ = app.emit(
        "tab:title",
        serde_json::json!({"label": label, "title": title}),
    );
}

pub fn layout_window(app: &AppHandle) {
    let state = app.state::<crate::AppState>();
    let active_label = {
        let t = state.tabs.lock().unwrap();
        t.list
            .iter()
            .find(|x| x.id == t.active && x.web)
            .map(|x| x.label.clone())
    };
    if let (Some(label), Some(win)) = (active_label, app.get_window("main")) {
        if let Some(wv) = app.get_webview(&label) {
            set_page_bounds(&win, &wv);
        }
    }
}

fn set_page_bounds(
    win: &tauri::Window,
    wv: &tauri::Webview,
) {
    let sf = win.scale_factor().unwrap_or(1.0);
    let ph = win.inner_size().unwrap_or_default();
    let chrome_px = (CHROME_H * sf).round() as i32;
    let h_px = ph.height as i32 - chrome_px;
    if h_px <= 0 {
        return;
    }
    let rect = tauri::Rect {
        position: tauri::PhysicalPosition::new(0, chrome_px).into(),
        size: tauri::PhysicalSize::new(ph.width, h_px as u32).into(),
    };
    let _ = wv.set_bounds(rect);
}

fn spawn_webview(
    app: &AppHandle,
    label: &str,
    url: &str,
    src: Arc<Mutex<String>>,
    pd: Option<PathBuf>,
) {
    let win = match app.get_window("main") {
        Some(w) => w,
        None => return,
    };
    let parsed = match tauri::Url::parse(url) {
        Ok(u) => u,
        Err(_) => return,
    };
    let app_h = app.clone();
    let app_nav = app.clone();
    let label_s = label.to_string();
    let src_nav = src.clone();

    let builder = WebviewBuilder::new(label, WebviewUrl::External(parsed))
        .initialization_script(PAGE_INIT.to_string())
        .zoom_hotkeys_enabled(true)
        .on_navigation(move |u| {
            *src_nav.lock().unwrap() = u.host_str().unwrap_or_default().to_string();
            let _ = app_nav.emit(
                "tab:url",
                serde_json::json!({"label": label_s, "url": u.to_string()}),
            );
            true
        })
        .on_page_load(|wv, payload| {
            let finished = matches!(payload.event(), tauri::webview::PageLoadEvent::Finished);
            let _ = wv.app_handle().emit(
                "tab:loading",
                serde_json::json!({"label": wv.label(), "loading": !finished}),
            );
            if finished {
                let h = wv.app_handle();
                let url = payload.url().to_string();
                let state = h.state::<crate::AppState>();
                let title = {
                    let t = state.tabs.lock().unwrap();
                    t.list
                        .iter()
                        .find(|t| t.label == wv.label())
                        .map(|t| t.title.clone())
                        .unwrap_or_default()
                };
                {
                    let mut s = state.store.lock().unwrap();
                    s.add_history(&url, &title);
                }
                let _ = h.emit(
                    "blocked",
                    serde_json::json!({"count": state.blocker.blocked()}),
                );
            }
        })
        .on_document_title_changed(|wv, title| {
            set_title(&wv.app_handle().clone(), &wv.label().to_string(), &title);
        })
        .on_new_window(move |u, _f| {
            let a = app_h.clone();
            let aa = a.clone();
            let uu = u.to_string();
            let _ = a.run_on_main_thread(move || {
                tab_web_new(&aa, &uu);
            });
            NewWindowResponse::Deny
        })
        .on_download(|_, _| true);

    let state = app.state::<crate::AppState>();
    let port = state.proxy_port;
    let builder = match tauri::Url::parse(&format!("http://127.0.0.1:{}", port)) {
        Ok(pu) => builder.proxy_url(pu),
        Err(_) => builder,
    };
    // контейнер профиля: изолированный или общий
    let builder = if let Some(p) = pd { builder.data_directory(p) } else { builder };

    let sf = win.scale_factor().unwrap_or(1.0);
    let ph = win.inner_size().unwrap_or_default();
    let chrome_px = (CHROME_H * sf).round() as i32;
    let h_px = (ph.height as i32 - chrome_px).max(1) as u32;
    match win.add_child(
        builder,
        tauri::PhysicalPosition::new(0, chrome_px),
        tauri::PhysicalSize::new(ph.width, h_px),
    ) {
        Ok(wv) => {
            set_page_bounds(&win, &wv);
        }
        Err(e) => {
            eprintln!("Sokol: не удалось создать webview: {}", e);
        }
    }
}
