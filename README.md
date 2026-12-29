# 🦅 Sokol

**Sokol** — быстрый и лёгкий браузер для Windows, написанный на **Rust**. Собран на стеке [Tauri 2](https://tauri.app) + WebView2 (движок Chromium), интерфейс — собственный, без тяжёлых фреймворков, со встроенной **блокировкой рекламы** на движке [adblock-rust](https://github.com/BraveSang/adblock-rust) (то же ядро, что в Brave).

> Fast, lightweight browser for Windows built with Rust (Tauri + WebView2) and built-in ad blocking powered by adblock-rust — the same filtering core as Brave.

## Возможности

- 🚫 **Блокировка рекламы и трекеров** — локальный фильтрующий прокси + движок adblock-rust
  - списки: EasyList, EasyPrivacy, uBlock Filters, AdGuard Russian (~100 000 правил)
  - свои списки по URL в настройках + кнопка «Обновить фильтры»
- 🗂 **Вкладки** — быстрый таб-стрип с фавиконками, спиннером загрузки, прогресс-баром
- 🔍 **Умная адресная строка** — URL или поиск (DuckDuckGo, Google, Bing, Brave, Яндекс)
- ⭐ **Закладки**, 🕘 **история** с поиском, панель «Новая вкладка» с плитками
- 🌓 **Тёмная/светлая тема**, 🇷🇺/🇬🇧 русский и английский интерфейс
- 🧅 **Изолирование вкладок** — каждая новая вкладка в собственном чистом контейнере (отдельные cookies/кэш/хранилище, контейнер удаляется при закрытии вкладки)
- 🧹 **«Очистить данные»** — полная выгрузка: закрытие всех web-вкладок (процессы уходят из ОЗУ), удаление контейнеров, истории и закладок
- ⌨️ Горячие клавиши: Ctrl+T / Ctrl+W / Ctrl+L / Ctrl+R / Ctrl+D / Ctrl+Tab / Ctrl+1..9
- 🖥 Свой интерфейс окна: рамка без системного заголовка, кнопки окна в стиле Windows 11
- ⬇️ Поддержка загрузки файлов, всплывающие окна открываются вкладками

## Скачивание

Готовые сборки: https://github.com/Yarik528/sokol-browser/releases

Требуется Windows 10/11 (WebView2 входит в состав системы; установщик докачает его при необходимости).

## Архитектура

```
ui/                  — интерфейс браузера (vanilla HTML/CSS/JS, без сборщиков)
src-tauri/src/
  main.rs            — приложение, команды IPC
  tabs.rs            — вкладки, дочерние webview, layout
  adblock.rs         — движок фильтров (adblock-rust), сборка правил
  proxy.rs           — локальный HTTP-прокси: CONNECT-фильтр по доменам + фильтр URL для http
  store.rs           — настройки, закладки, история (JSON в %APPDATA%)
src-tauri/filters/   — списки фильтров, компилируются в бинарник
```

Блокировка реализована локальным прокси: страницы ходят через `127.0.0.1`, прокси проверяет каждый
запрос движком adblock-rust (правила EasyList/EasyPrivacy/uBlock/AdGuard RU) и отклоняет рекламные.

## Сборка

На Windows:

```bash
cargo install tauri-cli
cd src-tauri
cargo tauri build
```

Кросс-сборка из Linux (как собран релиз):

```bash
cargo install cargo-xwin
sudo apt install clang llvm lld        # llvm-rc, lld-link, clang-cl
cd src-tauri
cargo xwin build --release --target x86_64-pc-windows-msvc
```

## Ограничения версии 0.1

- Фильтрация на сетевом уровне; косметическая фильтрация (скрытие рекламных блоков в DOM) в планах
- Внутри HTTPS-туннелей (CONNECT) блокировка по домену — правил с точным путём для https-доменов часть не применяется
- Масштабирование страницы (Ctrl+/-) работает внутри страниц (горячие клавиши WebView2)

## Лицензия

MIT. Списки фильтров принадлежат их авторам (EasyList, EasyPrivacy — CC-BY-SA; uBlock filters — GPL-3.0; AdGuard — GPL-3.0).
