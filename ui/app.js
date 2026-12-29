/* Sokol Browser — интерфейс */
"use strict";

const T = window.__TAURI__;
const inv = (cmd, args = {}) => T.core.invoke(cmd, args);
const listen = (ev, fn) => T.event.listen(ev, fn);
const win = () => T.window.getCurrentWindow();

/* ---------- i18n ---------- */
const I18N = {
  ru: {
    tagline: "Быстрый браузер с блокировкой рекламы",
    searchPh: "Поиск в интернете или адрес сайта",
    statBlocked: "заблокировано",
    statRules: "правил в фильтрах",
    statEngine: "движок фильтров",
    newTab: "Новая вкладка",
    bookmarks: "Закладки",
    history: "История",
    settings: "Настройки",
    about: "О Sokol",
    theme: "Сменить тему",
    lang: "Сменить язык (EN)",
    updFilters: "Обновить фильтры",
    noBookmarks: "Закладок пока нет. Нажмите ★ в адресной строке.",
    noHistory: "История пуста.",
    addCurrent: "Добавить текущую страницу",
    clearHistory: "Очистить историю",
    searchHistory: "Поиск по истории",
    settLang: "Язык интерфейса",
    settTheme: "Тема",
    settSearch: "Поисковая система",
    settAdblock: "Блокировка рекламы",
    settAdblockD: "Локальный фильтр на движке adblock-rust",
    settCustom: "Свои списки фильтров (по одному URL на строку)",
    settFilters: "Списки фильтров",
    settHK: "Горячие клавиши",
    updStarted: "Обновление фильтров запущено…",
    filtersUpdated: "Фильтры обновлены",
    saved: "Сохранено",
    aboutText: "Sokol — лёгкий браузер на Rust (Tauri + WebView2) со встроенной блокировкой рекламы на движке adblock-rust (то же ядро, что у Brave).",
    version: "Версия",
    repo: "Исходный код",
    hkNew: "Новая вкладка", hkClose: "Закрыть вкладку", hkUrl: "Адресная строка",
    hkReload: "Обновить", hkNext: "Следующая вкладка", hkPrev: "Предыдущая вкладка",
    hkBm: "В закладки", hkHist: "История", hkSett: "Настройки",
    closed: "Вкладка закрыта",
    engineOn: "Блокировка рекламы включена",
    engineOff: "Блокировка рекламы выключена",
    back: "Назад", fwd: "Вперёд", reload: "Обновить",
    secOk: "Защищённое соединение", secWarn: "Незащищённое соединение",
    settIsolation: "Изолирование вкладок",
    settIsolationD: "Каждая новая вкладка — отдельный чистый контейнер: свои cookies, кэш и хранилище. Контейнер удаляется при закрытии вкладки. Применяется к новым вкладкам.",
    settData: "Данные браузера",
    clearSiteData: "Очистить данные сайтов",
    clearAllData: "Очистить всё (история, закладки, данные сайтов)",
    confirmClear: "Точно очистить?",
    dataCleared: "Данные очищены, память выгружена",
    isoHint: "Изолированная вкладка",
  },
  en: {
    tagline: "Fast browser with ad blocking",
    searchPh: "Search the web or enter address",
    statBlocked: "blocked",
    statRules: "filter rules",
    statEngine: "filter engine",
    newTab: "New tab",
    bookmarks: "Bookmarks",
    history: "History",
    settings: "Settings",
    about: "About Sokol",
    theme: "Toggle theme",
    lang: "Switch language (RU)",
    updFilters: "Update filters",
    noBookmarks: "No bookmarks yet. Click ★ in the address bar.",
    noHistory: "History is empty.",
    addCurrent: "Add current page",
    clearHistory: "Clear history",
    searchHistory: "Search history",
    settLang: "UI language",
    settTheme: "Theme",
    settSearch: "Search engine",
    settAdblock: "Ad blocking",
    settAdblockD: "Local filter powered by adblock-rust",
    settCustom: "Custom filter lists (one URL per line)",
    settFilters: "Filter lists",
    settHK: "Keyboard shortcuts",
    updStarted: "Filter update started…",
    filtersUpdated: "Filters updated",
    saved: "Saved",
    aboutText: "Sokol is a lightweight browser built with Rust (Tauri + WebView2) with built-in ad blocking powered by adblock-rust (the same core as Brave).",
    version: "Version",
    repo: "Source code",
    hkNew: "New tab", hkClose: "Close tab", hkUrl: "Address bar",
    hkReload: "Reload", hkNext: "Next tab", hkPrev: "Previous tab",
    hkBm: "Bookmark", hkHist: "History", hkSett: "Settings",
    closed: "Tab closed",
    engineOn: "Ad blocking enabled",
    engineOff: "Ad blocking disabled",
    back: "Back", fwd: "Forward", reload: "Reload",
    secOk: "Secure connection", secWarn: "Insecure connection",
    settIsolation: "Tab isolation",
    settIsolationD: "Each new tab runs in its own clean container: separate cookies, cache and storage. The container is deleted when the tab closes. Applies to new tabs.",
    settData: "Browser data",
    clearSiteData: "Clear site data",
    clearAllData: "Clear everything (history, bookmarks, site data)",
    confirmClear: "Really clear?",
    dataCleared: "Data cleared, memory released",
    isoHint: "Isolated tab",
  },
};

const ENGINES = { ddg: "DuckDuckGo", google: "Google", bing: "Bing", brave: "Brave", yandex: "Яндекс" };

const DEFAULT_TILES = [
  { title: "YouTube", url: "https://www.youtube.com/" },
  { title: "ВКонтакте", url: "https://vk.com/" },
  { title: "Wikipedia", url: "https://ru.wikipedia.org/" },
  { title: "GitHub", url: "https://github.com/" },
  { title: "Habr", url: "https://habr.com/ru/" },
  { title: "Ozon", url: "https://www.ozon.ru/" },
  { title: "Reddit", url: "https://www.reddit.com/" },
  { title: "Twitch", url: "https://www.twitch.tv/" },
];

/* ---------- Состояние ---------- */
let S = {
  tabs: [],
  settings: { language: "ru", theme: "dark", adblock: true, search: "ddg", custom_filter_urls: [] },
  bookmarks: [],
  history: [],
  blocked: 0,
  engineReady: false,
  rules: 0,
};
let menuOpen = false;
let engineChips = Object.keys(ENGINES);
let engineIdx = 0;

const t = (k) => (I18N[S.settings.language] || I18N.ru)[k] || I18N.ru[k] || k;
const $ = (id) => document.getElementById(id);
const esc = (s) => String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
const activeTab = () => S.tabs.find((x) => x.active);
const hostOf = (u) => { try { return new URL(u).hostname; } catch { return ""; } };
const faviconUrl = (u) => `https://icons.duckduckgo.com/ip3/${hostOf(u)}.ico`;

function toast(msg) {
  const el = document.createElement("div");
  el.className = "toast";
  el.textContent = msg;
  $("toasts").appendChild(el);
  setTimeout(() => el.remove(), 2600);
}

/* ---------- Рендер вкладок ---------- */
function renderTabs() {
  const box = $("tabs");
  box.innerHTML = "";
  for (const tb of S.tabs) {
    const d = document.createElement("div");
    d.className = "tab" + (tb.active ? " active" : "");
    d.title = tb.title || t("newTab");
    const letter = (tb.title || hostOf(tb.url) || "S").trim().charAt(0).toUpperCase();
    const iso = tb.isolated ? `<span class="isobadge" title="${esc(t("isoHint"))}"><svg viewBox="0 0 24 24" width="11" height="11"><path d="M12 3l7 3v5c0 4.6-3 8.4-7 10-4-1.6-7-5.4-7-10V6l7-3z" fill="none" stroke="currentColor" stroke-width="2"/></svg></span>` : "";
    d.innerHTML = `
      <span class="fav${tb.loading ? " spin" : ""}">${tb.url && tb.web ? `<img src="${esc(faviconUrl(tb.url))}" onerror="this.remove()">` : ""}${!tb.web || !tb.url ? letter : ""}</span>
      ${iso}
      <span class="ttl">${esc(tb.title || (tb.web ? hostOf(tb.url) : t("newTab")))}</span>
      <span class="close" title="${esc(t("closed"))}">
        <svg viewBox="0 0 24 24" width="12" height="12"><path d="M6 6l12 12M18 6L6 18" stroke="currentColor" stroke-width="2"/></svg>
      </span>`;
    d.addEventListener("click", () => inv("tab_activate", { label: tb.label }));
    d.querySelector(".close").addEventListener("click", (e) => {
      e.stopPropagation();
      inv("tab_close", { label: tb.label });
    });
    box.appendChild(d);
  }
  const sp = activeTab();
  document.body.classList.toggle("startmode", !sp || !sp.web);
}

/* ---------- Старт-страница ---------- */
function renderStart() {
  applyTexts();
  $("stat-blocked").textContent = S.blocked.toLocaleString(S.settings.language === "ru" ? "ru-RU" : "en-US");
  $("stat-rules").textContent = S.engineReady ? S.rules.toLocaleString(S.settings.language === "ru" ? "ru-RU" : "en-US") : "…";
  $("stat-engine").textContent = S.engineReady ? "OK" : "…";
  $("sp-engine").textContent = ENGINES[engineChips[engineIdx]];

  const tiles = S.bookmarks.length ? S.bookmarks.slice(0, 12) : DEFAULT_TILES;
  const q = $("sp-quick");
  q.innerHTML = "";
  for (const b of tiles) {
    const d = document.createElement("div");
    d.className = "qtile";
    const letter = (b.title || hostOf(b.url) || "?").charAt(0).toUpperCase();
    d.innerHTML = `
      <span class="qfav"><img src="${esc(faviconUrl(b.url))}" onerror="this.outerHTML='${letter}'"></span>
      <span class="qname">${esc(b.title || hostOf(b.url))}</span>`;
    d.addEventListener("click", () => navigateCurrent(b.url));
    q.appendChild(d);
  }
}

function applyTexts() {
  document.querySelectorAll("[data-i18n]").forEach((el) => { el.textContent = t(el.dataset.i18n); });
  document.querySelectorAll("[data-i18n-ph]").forEach((el) => { el.placeholder = t(el.dataset.i18nPh); });
  $("back").title = t("back");
  $("forward").title = t("fwd");
  $("reload").title = t("reload");
}

/* ---------- Адресная строка ---------- */
function renderUrlbar() {
  const tb = activeTab();
  const input = $("url");
  if (document.activeElement !== input) {
    input.value = tb && tb.web ? tb.url : "";
  }
  const wrap = $("urlwrap");
  const isHttp = tb && tb.url && tb.url.startsWith("http://");
  wrap.classList.toggle("warn", !!isHttp);
  $("secicon").innerHTML = tb && tb.web && tb.url
    ? (isHttp
      ? `<svg viewBox="0 0 24 24" width="13" height="13" title="${esc(t("secWarn"))}"><path d="M12 3l7 3v5c0 4.6-3 8.4-7 10-4-1.6-7-5.4-7-10V6l7-3z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/><path d="M9 12l6 6M15 12l-6 6" stroke="currentColor" stroke-width="1.6"/></svg>`
      : `<svg viewBox="0 0 24 24" width="13" height="13" title="${esc(t("secOk"))}"><rect x="5" y="10" width="14" height="10" rx="2" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M8 10V7a4 4 0 0 1 8 0v3" fill="none" stroke="currentColor" stroke-width="1.8"/></svg>`)
    : "";
  const bm = tb && tb.web && S.bookmarks.some((b) => b.url === tb.url);
  $("star").classList.toggle("bm", !!bm);
  $("shield").classList.toggle("on", !!S.settings.adblock);
  $("shield").classList.toggle("off", !S.settings.adblock);
  $("blocked-n").textContent = S.blocked > 999 ? (S.blocked / 1000).toFixed(1) + "k" : String(S.blocked);
}

function navigateCurrent(input) {
  const tb = activeTab();
  if (!tb) return;
  inv("tab_navigate", { label: tb.label, input });
}

/* ---------- Панели ---------- */
let panelKind = null;

function openPanel(kind) {
  panelKind = kind;
  $("panel").classList.remove("hidden");
  $("panel-title").textContent = t(kind);
  renderPanel();
}
function closePanel() {
  panelKind = null;
  $("panel").classList.add("hidden");
}
function renderPanel() {
  const b = $("panel-body");
  b.innerHTML = "";
  if (panelKind === "bookmarks") {
    if (!S.bookmarks.length) {
      b.innerHTML = `<div class="pempty">${esc(t("noBookmarks"))}</div>`;
      return;
    }
    for (const bm of S.bookmarks) row(b, bm);
  } else if (panelKind === "history") {
    const si = document.createElement("input");
    si.className = "psearch";
    si.placeholder = t("searchHistory");
    let timer = null;
    si.addEventListener("input", () => {
      clearTimeout(timer);
      timer = setTimeout(async () => { S.history = await inv("hist_search", { q: si.value }); renderHistoryList(b, si); }, 150);
    });
    b.appendChild(si);
    const clr = document.createElement("button");
    clr.className = "pbtn";
    clr.textContent = t("clearHistory");
    clr.style.marginBottom = "10px";
    clr.addEventListener("click", async () => { await inv("hist_clear"); S.history = []; renderPanel(); });
    b.appendChild(clr);
    renderHistoryList(b, si);
  } else if (panelKind === "settings") {
    renderSettings(b);
  } else if (panelKind === "about") {
    b.innerHTML = `
      <div style="text-align:center;padding:18px 0">
        <svg viewBox="0 0 48 48" width="56" height="56" style="margin:0 auto 10px">
          <defs><linearGradient id="lg2" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#ffc061"/><stop offset="1" stop-color="#f58a1f"/></linearGradient></defs>
          <rect x="1" y="1" width="46" height="46" rx="12" fill="none" stroke="url(#lg2)" stroke-width="2"/>
          <path d="M10 30 L24 12 L38 30 L31.5 30 L24 19.5 L16.5 30 Z" fill="url(#lg2)"/>
          <path d="M17 35 L24 26 L31 35 L26.5 35 L24 31.5 L21.5 35 Z" fill="url(#lg2)" opacity="0.75"/>
        </svg>
        <h3 style="font-size:18px">Sokol</h3>
        <p style="color:var(--dim);margin-top:4px">${esc(t("version"))} 0.1.0</p>
        <p style="margin-top:14px;font-size:12.5px;line-height:1.5">${esc(t("aboutText"))}</p>
        <p style="margin-top:14px;color:var(--dim);font-size:11px">Tauri · WebView2 · adblock-rust · EasyList · EasyPrivacy · uBlock · AdGuard RU</p>
      </div>`;
  }
}

function row(b, item) {
  const d = document.createElement("div");
  d.className = "prow";
  const letter = (item.title || hostOf(item.url) || "?").charAt(0).toUpperCase();
  d.innerHTML = `
    <span class="pfav"><img src="${esc(faviconUrl(item.url))}" onerror="this.outerHTML='${esc(letter)}'"></span>
    <div class="pmain">
      <div class="pt">${esc(item.title || hostOf(item.url))}</div>
      <div class="pu">${esc(item.url)}</div>
    </div>
    <button class="pdel" title="✕"><svg viewBox="0 0 24 24" width="13" height="13"><path d="M6 6l12 12M18 6L6 18" stroke="currentColor" stroke-width="2"/></svg></button>`;
  d.addEventListener("click", () => { navigateCurrent(item.url); closePanel(); });
  d.querySelector(".pdel").addEventListener("click", async (e) => {
    e.stopPropagation();
    await inv("bm_remove", { id: item.id });
    S.bookmarks = S.bookmarks.filter((x) => x.id !== item.id);
    renderPanel(); renderUrlbar(); renderStart();
  });
  b.appendChild(d);
}

function renderHistoryList(box) {
  const old = box.querySelector("#hlist");
  if (old) old.remove();
  const list = document.createElement("div");
  list.id = "hlist";
  if (!S.history.length) {
    list.innerHTML = `<div class="pempty">${esc(t("noHistory"))}</div>`;
  } else {
    for (const h of S.history) {
      const d = document.createElement("div");
      d.className = "prow";
      const tm = new Date(h.ts);
      const hh = String(tm.getHours()).padStart(2, "0") + ":" + String(tm.getMinutes()).padStart(2, "0");
      const letter = (h.title || hostOf(h.url) || "?").charAt(0).toUpperCase();
      d.innerHTML = `
        <span class="pfav"><img src="${esc(faviconUrl(h.url))}" onerror="this.outerHTML='${esc(letter)}'"></span>
        <div class="pmain">
          <div class="pt">${esc(h.title || hostOf(h.url))}</div>
          <div class="pu">${esc(hostOf(h.url))} · ${hh}</div>
        </div>`;
      d.addEventListener("click", () => { navigateCurrent(h.url); closePanel(); });
      list.appendChild(d);
    }
  }
  box.appendChild(list);
}

function renderSettings(b) {
  const mk = (label, sub, ctrl) => {
    const d = document.createElement("div");
    d.className = "setrow";
    d.innerHTML = `<div class="sl"><b>${esc(label)}</b>${sub ? `<span>${esc(sub)}</span>` : ""}</div>`;
    d.appendChild(ctrl);
    b.appendChild(d);
  };
  const sel = (opts, cur, onch) => {
    const s = document.createElement("select");
    s.className = "psel";
    for (const [v, name] of opts) {
      const o = document.createElement("option");
      o.value = v; o.textContent = name;
      if (v === cur) o.selected = true;
      s.appendChild(o);
    }
    s.addEventListener("change", () => onch(s.value));
    return s;
  };
  const sw = (cur, onch) => {
    const s = document.createElement("div");
    s.className = "switch" + (cur ? " on" : "");
    s.addEventListener("click", () => { const on = !s.classList.contains("on"); s.classList.toggle("on", on); onch(on); });
    return s;
  };
  mk(t("settLang"), "", sel([["ru", "Русский"], ["en", "English"]], S.settings.language, async (v) => { await setSetting("language", v); }));
  mk(t("settTheme"), "", sel([["dark", "Тёмная / Dark"], ["light", "Светлая / Light"]], S.settings.theme, async (v) => { await setSetting("theme", v); }));
  mk(t("settSearch"), "", sel(Object.entries(ENGINES), S.settings.search, async (v) => { await setSetting("search", v); }));
  mk(t("settAdblock"), t("settAdblockD"), sw(S.settings.adblock, async (on) => {
    await setSetting("adblock", on);
    toast(on ? t("engineOn") : t("engineOff"));
    renderUrlbar();
  }));
  mk(t("settIsolation"), t("settIsolationD"), sw(S.settings.isolation, async (on) => {
    await setSetting("isolation", on);
    toast(t("settIsolation") + (on ? " ✓" : " ✕"));
  }));

  const dsec = document.createElement("div");
  dsec.className = "setrow";
  dsec.style.flexDirection = "column";
  dsec.style.alignItems = "stretch";
  dsec.innerHTML = `<div class="sl"><b>${esc(t("settData"))}</b></div>`;
  const mkClear = (label, all) => {
    const b = document.createElement("button");
    b.className = "pbtn";
    b.style.cssText = "align-self:flex-start;color:var(--danger);border:1px solid var(--line);margin-top:8px";
    b.textContent = label;
    b.addEventListener("click", async () => {
      if (b.dataset.confirm !== "1") {
        b.dataset.confirm = "1";
        b.textContent = t("confirmClear");
        return;
      }
      b.disabled = true;
      await inv("clear_data", { bookmarks: all });
      b.dataset.confirm = "";
      b.textContent = label;
      b.disabled = false;
    });
    return b;
  };
  dsec.appendChild(mkClear(t("clearSiteData"), false));
  dsec.appendChild(mkClear(t("clearAllData"), true));
  b.appendChild(dsec);

  const fl = document.createElement("div");
  fl.className = "setrow";
  fl.style.flexDirection = "column";
  fl.style.alignItems = "stretch";
  fl.innerHTML = `<div class="sl"><b>${esc(t("settCustom"))}</b></div>`;
  const ta = document.createElement("textarea");
  ta.className = "ptexta";
  ta.placeholder = "https://example.com/mylist.txt";
  ta.value = (S.settings.custom_filter_urls || []).join("\n");
  fl.appendChild(ta);
  const saveB = document.createElement("button");
  saveB.className = "pbtn primary";
  saveB.style.marginTop = "8px";
  saveB.style.alignSelf = "flex-start";
  saveB.textContent = t("updFilters");
  saveB.addEventListener("click", async () => {
    const urls = ta.value.split("\n").map((x) => x.trim()).filter(Boolean);
    await setSetting("custom_filter_urls", urls);
    await inv("filters_update");
    toast(t("updStarted"));
    closePanel();
  });
  fl.appendChild(saveB);
  b.appendChild(fl);

  const hk = document.createElement("div");
  hk.className = "setrow";
  hk.style.flexDirection = "column";
  hk.style.alignItems = "stretch";
  hk.innerHTML = `<div class="sl"><b>${esc(t("settHK"))}</b></div>
    <div class="hkrow"><span>${esc(t("hkNew"))}</span><kbd>Ctrl+T</kbd></div>
    <div class="hkrow"><span>${esc(t("hkClose"))}</span><kbd>Ctrl+W</kbd></div>
    <div class="hkrow"><span>${esc(t("hkUrl"))}</span><kbd>Ctrl+L</kbd></div>
    <div class="hkrow"><span>${esc(t("hkReload"))}</span><kbd>Ctrl+R</kbd></div>
    <div class="hkrow"><span>${esc(t("hkNext"))}</span><kbd>Ctrl+Tab</kbd></div>
    <div class="hkrow"><span>${esc(t("hkPrev"))}</span><kbd>Ctrl+Shift+Tab</kbd></div>
    <div class="hkrow"><span>${esc(t("hkBm"))}</span><kbd>Ctrl+D</kbd></div>
    <div class="hkrow"><span>${esc(t("hkHist"))}</span><kbd>Ctrl+H</kbd></div>
    <div class="hkrow"><span>${esc(t("hkSett"))}</span><kbd>Ctrl+,</kbd></div>`;
  b.appendChild(hk);
}

/* ---------- Меню ---------- */
function buildMenu() {
  const m = $("menu");
  const items = [
    ["newtab", t("newTab"), `<svg viewBox="0 0 24 24" width="15" height="15"><path d="M12 5v14M5 12h14" stroke="currentColor" stroke-width="2"/></svg>`, () => inv("tab_new", {})],
    ["sep"],
    ["bookmarks", t("bookmarks"), `<svg viewBox="0 0 24 24" width="15" height="15"><path d="M6 3h12v18l-6-4-6 4V3z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/></svg>`, () => openPanel("bookmarks")],
    ["history", t("history"), `<svg viewBox="0 0 24 24" width="15" height="15"><circle cx="12" cy="12" r="8" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M12 8v4l3 2" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/></svg>`, () => openPanel("history")],
    ["sep"],
    ["settings", t("settings"), `<svg viewBox="0 0 24 24" width="15" height="15"><circle cx="12" cy="12" r="3" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M12 2v3M12 19v3M2 12h3M19 12h3M4.9 4.9l2.1 2.1M17 17l2.1 2.1M19.1 4.9L17 7M7 17l-2.1 2.1" stroke="currentColor" stroke-width="1.8"/></svg>`, () => openPanel("settings")],
    ["filters", t("updFilters"), `<svg viewBox="0 0 24 24" width="15" height="15"><path d="M20 12a8 8 0 1 1-2.34-5.66" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/><path d="M20 4v4h-4" fill="none" stroke="currentColor" stroke-width="1.8"/></svg>`, () => { inv("filters_update"); toast(t("updStarted")); }],
    ["sep"],
    ["theme", t("theme"), `<svg viewBox="0 0 24 24" width="15" height="15"><path d="M12 3a9 9 0 1 0 9 9 7 7 0 0 1-9-9z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/></svg>`, () => setSetting("theme", S.settings.theme === "dark" ? "light" : "dark")],
    ["lang", t("lang"), `<svg viewBox="0 0 24 24" width="15" height="15"><path d="M3 5h10M8 3v2M11 5c-1 4-4 7-7 8M6 8c1 3 4 6 8 8" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/><path d="M14 21l4-9 4 9M15.5 18h5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/></svg>`, () => setSetting("language", S.settings.language === "ru" ? "en" : "ru")],
    ["about", t("about"), `<svg viewBox="0 0 24 24" width="15" height="15"><circle cx="12" cy="12" r="9" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M12 11v5M12 7.5v.5" stroke="currentColor" stroke-width="2" stroke-linecap="round"/></svg>`, () => openPanel("about")],
    ["sep"],
    ["exit", "Выход / Exit", `<svg viewBox="0 0 24 24" width="15" height="15"><path d="M10 4H6a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h4M14 8l4 4-4 4M18 12H9" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></svg>`, () => win().close()],
  ];
  m.innerHTML = "";
  for (const it of items) {
    if (it[0] === "sep") {
      const s = document.createElement("div");
      s.className = "msep";
      m.appendChild(s);
      continue;
    }
    const d = document.createElement("button");
    d.className = "mitem";
    d.innerHTML = `${it[2]}<span>${esc(it[1])}</span>`;
    d.addEventListener("click", () => { it[3](); toggleMenu(false); });
    m.appendChild(d);
  }
}
function toggleMenu(force) {
  menuOpen = force !== undefined ? force : !menuOpen;
  if (menuOpen && !$("menu").children.length) buildMenu();
  $("menu").classList.toggle("hidden", !menuOpen);
}

/* ---------- Настройки ---------- */
async function setSetting(key, value) {
  S.settings[key] = value;
  applyThemeLang();
  renderUrlbar();
  renderStart();
  await inv("set_setting", { key, value });
}
function applyThemeLang() {
  document.body.dataset.theme = S.settings.theme;
  document.documentElement.lang = S.settings.language;
  applyTexts();
}

/* ---------- Горячие клавиши ---------- */
function handleShortcut(key, shift) {
  const tb = activeTab();
  switch (key) {
    case "t": inv("tab_new", {}); break;
    case "w": if (tb) inv("tab_close", { label: tb.label }); break;
    case "l": { $("url").focus(); $("url").select(); break; }
    case "r":
    case "f5": if (tb && tb.web) inv("tab_reload", { label: tb.label }); break;
    case "d": if (tb && tb.web) toggleBookmark(); break;
    case "tab": cycleTab(!!shift); break;
    case "h": openPanel("history"); break;
    case ",": openPanel("settings"); break;
  }
}
function cycleTab(back) {
  const i = S.tabs.findIndex((x) => x.active);
  if (i < 0) return;
  const n = S.tabs.length;
  const j = back ? (i - 1 + n) % n : (i + 1) % n;
  inv("tab_activate", { label: S.tabs[j].label });
}
function toggleBookmark() {
  const tb = activeTab();
  if (!tb || !tb.web) return;
  const ex = S.bookmarks.find((b) => b.url === tb.url);
  if (ex) {
    inv("bm_remove", { id: ex.id });
    S.bookmarks = S.bookmarks.filter((b) => b.id !== ex.id);
    toast("★ −1");
  } else {
    inv("bm_add", { title: tb.title || hostOf(tb.url), url: tb.url });
    S.bookmarks.push({ id: 0, title: tb.title, url: tb.url, ts: 0 });
    toast("★ +1");
  }
  renderUrlbar(); renderStart();
}

/* ---------- События от ядра ---------- */
listen("tabs", (e) => {
  S.tabs = e.payload;
  renderTabs();
  renderUrlbar();
  renderStart();
});
listen("tab:url", (e) => {
  const tb = S.tabs.find((x) => x.label === e.payload.label);
  if (tb) tb.url = e.payload.url;
  renderUrlbar();
  renderTabs();
});
listen("tab:title", (e) => {
  const tb = S.tabs.find((x) => x.label === e.payload.label);
  if (tb) tb.title = e.payload.title;
  renderTabs();
});
listen("tab:loading", (e) => {
  const tb = S.tabs.find((x) => x.label === e.payload.label);
  if (tb) tb.loading = e.payload.loading;
  const p = $("progress");
  p.classList.toggle("on", !!(activeTab() && activeTab().loading));
  const bar = $("progress-bar");
  bar.classList.toggle("animate", !!(activeTab() && activeTab().loading));
  renderTabs();
});
listen("blocked", (e) => {
  S.blocked = e.payload.count;
  renderUrlbar();
  if (!$("startpage").getBoundingClientRect().width || document.body.classList.contains("startmode")) renderStart();
});
listen("engine", (e) => {
  S.engineReady = true;
  S.rules = e.payload.rules;
  renderStart();
  toast(t("filtersUpdated"));
});
listen("data-cleared", async () => {
  const st = await inv("state_get");
  S.bookmarks = st.bookmarks;
  S.history = st.history;
  S.blocked = st.blocked;
  S.engineReady = st.engine_ready;
  S.rules = st.rules;
  renderUrlbar();
  renderStart();
  toast(t("dataCleared"));
});
listen("shortcut", (e) => handleShortcut(e.payload.key, e.payload.shift));

/* ---------- Инициализация ---------- */
async function main() {
  const st = await inv("state_get");
  S.settings = st.settings;
  S.bookmarks = st.bookmarks;
  S.history = st.history;
  S.blocked = st.blocked;
  S.engineReady = st.engine_ready;
  S.rules = st.rules;
  engineIdx = Math.max(0, engineChips.indexOf(S.settings.search));

  applyThemeLang();
  renderStart();
  renderTabs();
  renderUrlbar();

  $("newtab").addEventListener("click", () => inv("tab_new", {}));
  $("back").addEventListener("click", () => { const tb = activeTab(); if (tb && tb.web) inv("tab_back", { label: tb.label }); });
  $("forward").addEventListener("click", () => { const tb = activeTab(); if (tb && tb.web) inv("tab_forward", { label: tb.label }); });
  $("reload").addEventListener("click", () => { const tb = activeTab(); if (tb && tb.web) inv("tab_reload", { label: tb.label }); });
  $("menubtn").addEventListener("click", (e) => { e.stopPropagation(); toggleMenu(); });
  document.addEventListener("click", (e) => {
    if (menuOpen && !$("menu").contains(e.target)) toggleMenu(false);
  });
  $("panel-close").addEventListener("click", closePanel);

  $("shield").addEventListener("click", () => setSetting("adblock", !S.settings.adblock).then(() => {
    toast(S.settings.adblock ? t("engineOn") : t("engineOff"));
    renderUrlbar();
  }));
  $("star").addEventListener("click", toggleBookmark);

  const urlInput = $("url");
  urlInput.addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      e.preventDefault();
      const v = urlInput.value.trim();
      if (v) { navigateCurrent(v); urlInput.blur(); }
    } else if (e.key === "Escape") {
      const tb = activeTab();
      urlInput.value = tb && tb.web ? tb.url : "";
      urlInput.blur();
    }
  });

  $("sp-search").addEventListener("submit", (e) => {
    e.preventDefault();
    const v = $("sp-input").value.trim();
    if (v) navigateCurrent(v);
  });
  $("sp-engine").addEventListener("click", () => {
    engineIdx = (engineIdx + 1) % engineChips.length;
    $("sp-engine").textContent = ENGINES[engineChips[engineIdx]];
    setSetting("search", engineChips[engineIdx]);
  });

  document.addEventListener("keydown", (e) => {
    if (e.ctrlKey || e.metaKey) {
      const k = (e.key || "").toLowerCase();
      if (k === "tab") { e.preventDefault(); handleShortcut("tab", e.shiftKey); }
      else if (/^[1-9]$/.test(k)) {
        e.preventDefault();
        const n = parseInt(k, 10);
        const idx = n === 9 ? S.tabs.length - 1 : n - 1;
        if (S.tabs[idx]) inv("tab_activate", { label: S.tabs[idx].label });
      } else if (["t", "w", "l", "r", "d", "h", ","].includes(k)) {
        e.preventDefault();
        handleShortcut(k, e.shiftKey);
      } else if (k === "p") { e.preventDefault(); }
    } else if (e.key === "F5") {
      e.preventDefault();
      handleShortcut("f5", false);
    } else if (e.key === "Escape" && panelKind) {
      closePanel();
    }
  });

  $("win-min").addEventListener("click", () => win().minimize());
  $("win-max").addEventListener("click", () => win().toggleMaximize());
  $("win-close").addEventListener("click", () => win().close());
  $("strip-drag").addEventListener("dblclick", () => win().toggleMaximize());
}

main();
