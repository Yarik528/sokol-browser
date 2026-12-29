#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod adblock;
mod proxy;
mod store;
mod tabs;

use std::sync::{Arc, Mutex};
use tauri::{Emitter, Manager};
use tabs::Tabs;

pub struct AppState {
    pub tabs: Mutex<Tabs>,
    pub store: Mutex<store::Store>,
    pub blocker: Arc<adblock::Blocker>,
    pub proxy_port: u16,
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            state_get,
            tab_new, tab_close, tab_activate, tab_navigate,
            tab_back, tab_forward, tab_reload,
            report_title, page_shortcut,
            bm_add, bm_remove, hist_clear, hist_search,
            set_setting, filters_update, clear_data
        ])
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::Resized(_) = event {
                tabs::layout_window(&window.app_handle());
            }
        })
        .setup(|app| {
            let handle = app.handle().clone();
            let data_dir = handle
                .path()
                .app_data_dir()
                .expect("не удалось определить каталог данных приложения");
            let _ = std::fs::create_dir_all(&data_dir);
            // изолированные контейнеры не живут между сессиями — убираем остатки
            if let Ok(rd) = std::fs::read_dir(data_dir.join("profiles")) {
                for e in rd.flatten() {
                    if e.file_name().to_string_lossy().starts_with("iso-") {
                        let _ = std::fs::remove_dir_all(e.path());
                    }
                }
            }
            let store = store::Store::load(&data_dir);
            let blocker = Arc::new(adblock::Blocker::new(store.settings.adblock));

            // Локальный прокси-фильтр рекламы (CONNECT + plain HTTP)
            let proxy_port = proxy::start(blocker.clone(), handle.clone());

            // Фоновая сборка движка фильтров
            {
                let b = blocker.clone();
                let dd = data_dir.clone();
                let h = handle.clone();
                let custom = store.settings.custom_filter_urls.clone();
                std::thread::spawn(move || {
                    let (engine, rules) = adblock::build_engine(&dd, &custom);
                    b.swap(engine, rules);
                    let _ = h.emit(
                        "engine",
                        serde_json::json!({"ready": true, "rules": rules}),
                    );
                });
            }

            app.manage(AppState {
                tabs: Mutex::new(Tabs::new()),
                store: Mutex::new(store),
                blocker,
                proxy_port,
            });

            tabs::init(&handle);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Sokol: ошибка запуска");
}

// ---------- Команды IPC ----------

#[tauri::command]
fn state_get(app: tauri::AppHandle) -> serde_json::Value {
    let state = app.state::<AppState>();
    let store = state.store.lock().unwrap();
    serde_json::json!({
        "settings": store.settings,
        "bookmarks": store.bookmarks,
        "history": store.history.iter().rev().take(200).collect::<Vec<_>>(),
        "blocked": state.blocker.blocked(),
        "engine_ready": state.blocker.ready(),
        "rules": state.blocker.rules(),
    })
}

#[tauri::command]
fn tab_new(app: tauri::AppHandle, url: Option<String>) {
    tabs::tab_new(&app, url);
}

#[tauri::command]
fn tab_close(app: tauri::AppHandle, label: String) {
    tabs::tab_close(&app, &label);
}

#[tauri::command]
fn tab_activate(app: tauri::AppHandle, label: String) {
    tabs::tab_activate(&app, &label);
}

#[tauri::command]
fn tab_navigate(app: tauri::AppHandle, label: String, input: String) {
    tabs::tab_navigate(&app, &label, &input);
}

#[tauri::command]
fn tab_back(app: tauri::AppHandle, label: String) {
    tabs::eval_tab(&app, &label, "history.back()");
}

#[tauri::command]
fn tab_forward(app: tauri::AppHandle, label: String) {
    tabs::eval_tab(&app, &label, "history.forward()");
}

#[tauri::command]
fn tab_reload(app: tauri::AppHandle, label: String) {
    tabs::eval_tab(&app, &label, "location.reload()");
}

#[tauri::command]
fn report_title(app: tauri::AppHandle, label: String, title: String) {
    tabs::set_title(&app, &label, &title);
}

#[tauri::command]
fn page_shortcut(app: tauri::AppHandle, key: String, shift: bool) {
    let _ = app.emit("shortcut", serde_json::json!({"key": key, "shift": shift}));
}

#[tauri::command]
fn bm_add(app: tauri::AppHandle, title: String, url: String) {
    let state = app.state::<AppState>();
    let mut s = state.store.lock().unwrap();
    s.add_bookmark(&title, &url);
}

#[tauri::command]
fn bm_remove(app: tauri::AppHandle, id: u64) {
    let state = app.state::<AppState>();
    let mut s = state.store.lock().unwrap();
    s.remove_bookmark(id);
}

#[tauri::command]
fn hist_clear(app: tauri::AppHandle) {
    let state = app.state::<AppState>();
    let mut s = state.store.lock().unwrap();
    s.clear_history();
}

#[tauri::command]
fn hist_search(app: tauri::AppHandle, q: String) -> Vec<store::HistEntry> {
    let state = app.state::<AppState>();
    let s = state.store.lock().unwrap();
    s.search_history(&q)
}

#[tauri::command]
fn set_setting(app: tauri::AppHandle, key: String, value: serde_json::Value) {
    let state = app.state::<AppState>();
    let mut s = state.store.lock().unwrap();
    match key.as_str() {
        "language" => {
            s.settings.language = value.as_str().unwrap_or("ru").to_string();
        }
        "theme" => {
            s.settings.theme = value.as_str().unwrap_or("dark").to_string();
        }
        "search" => {
            s.settings.search = value.as_str().unwrap_or("ddg").to_string();
        }
        "adblock" => {
            let on = value.as_bool().unwrap_or(true);
            s.settings.adblock = on;
            state.blocker.set_enabled(on);
        }
        "isolation" => {
            s.settings.isolation = value.as_bool().unwrap_or(false);
        }
        "custom_filter_urls" => {
            s.settings.custom_filter_urls = value
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|v| v.as_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default();
        }
        _ => {}
    }
    s.save_settings();
}

#[tauri::command]
fn filters_update(app: tauri::AppHandle) {
    let state = app.state::<AppState>();
    let custom = state.store.lock().unwrap().settings.custom_filter_urls.clone();
    let b = state.blocker.clone();
    let dd = app.path().app_data_dir().unwrap_or_default();
    let h = app.clone();
    std::thread::spawn(move || {
        let (engine, rules) = adblock::build_engine(&dd, &custom);
        b.swap(engine, rules);
        let _ = h.emit(
            "engine",
            serde_json::json!({"ready": true, "rules": rules}),
        );
    });
}

/// Полная очистка данных: закрытие всех web-вкладок (выгрузка процессов WebView2
/// из памяти), удаление контейнеров профилей с диска, очистка истории и закладок.
#[tauri::command]
fn clear_data(app: tauri::AppHandle, bookmarks: bool) {
    let state = app.state::<AppState>();
    let web_labels: Vec<String> = {
        let t = state.tabs.lock().unwrap();
        t.list
            .iter()
            .filter(|x| x.web)
            .map(|x| x.label.clone())
            .collect()
    };
    let start_label = {
        let t = state.tabs.lock().unwrap();
        t.list.iter().find(|x| !x.web).map(|x| x.label.clone())
    };
    for l in web_labels {
        tabs::tab_close(&app, &l);
    }
    if let Some(sl) = start_label {
        tabs::tab_activate(&app, &sl);
    } else {
        tabs::tab_start_new(&app);
        tabs::emit_tabs(&app);
    }
    {
        let mut s = state.store.lock().unwrap();
        s.clear_history();
        if bookmarks {
            s.clear_bookmarks();
        }
    }
    // процессы закрываются асинхронно — удаляем контейнеры с задержкой
    let dd = app.path().app_data_dir().unwrap_or_default();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(1500));
        let _ = std::fs::remove_dir_all(dd.join("profiles"));
        let _ = std::fs::remove_dir_all(dd.join("webview-profile"));
    });
    let _ = app.emit("data-cleared", true);
}
