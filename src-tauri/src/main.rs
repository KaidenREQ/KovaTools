#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod scanners;
mod steam;
mod store;
mod torrent;

use serde_json::{json, Value};
use std::{collections::HashMap, process::Command, sync::{atomic::{AtomicU64, Ordering}, Mutex}, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};
use store::{Game, Store};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, State, WindowEvent,
};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt as _};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

struct AppState {
    store: Store,
    torrents: torrent::Torrents,
    cache: Mutex<Option<Vec<Game>>>,
    owned: Mutex<(u64, HashMap<String, u64>)>,
}

static COUNTER: AtomicU64 = AtomicU64::new(0);
fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn split_args(s: &str) -> Vec<String> {
    let (mut out, mut cur, mut q, mut has) = (vec![], String::new(), None::<char>, false);
    for c in s.chars() {
        match q {
            Some(qc) => { if c == qc { q = None } else { cur.push(c) } }
            None => {
                if c == '"' || c == '\'' { q = Some(c); has = true; }
                else if c.is_whitespace() {
                    if has || !cur.is_empty() { out.push(std::mem::take(&mut cur)); has = false; }
                } else { cur.push(c); }
            }
        }
    }
    if has || !cur.is_empty() { out.push(cur); }
    out
}
fn parse_env(s: &str) -> Vec<(String, String)> {
    s.lines().filter_map(|l| {
        let i = l.find('=')?;
        if i == 0 { return None; }
        Some((l[..i].trim().to_string(), l[i + 1..].trim().to_string()))
    }).collect()
}

fn apply_patch(g: &mut Game, p: &Value) {
    let Some(o) = p.as_object() else { return };
    for (k, v) in o {
        match k.as_str() {
            "name" => if let Some(s) = v.as_str() { g.name = s.chars().take(120).collect() },
            "path" => if let Some(s) = v.as_str() { g.path = s.into() },
            "args" => if let Some(s) = v.as_str() { g.args = s.into() },
            "env" => if let Some(s) = v.as_str() { g.env = s.into() },
            "wrapper" => if let Some(s) = v.as_str() { g.wrapper = s.into() },
            "cwd" => if let Some(s) = v.as_str() { g.cwd = s.into() },
            "cover" => if let Some(s) = v.as_str() { g.cover = s.into() },
            "favorite" => if let Some(b) = v.as_bool() { g.favorite = b },
            _ => {}
        }
    }
}

fn new_manual(v: &Value) -> Option<Game> {
    let path = v["path"].as_str().filter(|p| !p.is_empty())?;
    let mut g = Game {
        id: format!("manual:{}-{}", now_ms(), COUNTER.fetch_add(1, Ordering::Relaxed)),
        source: "manual".into(),
        name: std::path::Path::new(path).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default(),
        ..Default::default()
    };
    apply_patch(&mut g, v);
    if g.name.trim().is_empty() { g.name = "Game".into(); }
    Some(g)
}

async fn owned_map(st: &AppState, key: &str, sid: &str) -> HashMap<String, u64> {
    if key.is_empty() || sid.is_empty() { return HashMap::new(); }
    {
        let g = st.owned.lock().unwrap();
        if now_ms().saturating_sub(g.0) < 300_000 { return g.1.clone(); }
    }
    let m = steam::owned(key, sid).await;
    *st.owned.lock().unwrap() = (now_ms(), m.clone());
    m
}

async fn list_games(st: &AppState, force: bool) -> Vec<Game> {
    let (steam_path, key, sid) = st.store.read(|d| (d.settings.steam_path.clone(), d.settings.steam_api_key.clone(), d.settings.steam_id.clone()));
    let need = force || st.cache.lock().unwrap().is_none();
    if need {
        let mut v = scanners::steam(&steam_path);
        v.extend(scanners::epic());
        *st.cache.lock().unwrap() = Some(v);
    }
    let owned = owned_map(st, &key, &sid).await;
    let detected = st.cache.lock().unwrap().clone().unwrap_or_default();
    st.store.read(|d| {
        let mut all: Vec<Game> = detected.into_iter().filter(|g| !d.hidden.contains(&g.id)).map(|mut g| {
            if let Some(m) = d.meta.get(&g.id) {
                g.args = m.args.clone(); g.env = m.env.clone(); g.wrapper = m.wrapper.clone(); g.cwd = m.cwd.clone();
                g.cover = m.cover.clone(); g.favorite = m.favorite; g.last_played = m.last_played; g.playtime_sec = m.playtime_sec;
            }
            if let Some(id) = &g.steam_app_id {
                if let Some(min) = owned.get(id) { g.playtime_sec = (*min as f64) * 60.0; }
            }
            g
        }).collect();
        all.extend(d.manual.iter().cloned());
        all
    })
}

fn bump(st: &AppState, id: &str, add_sec: f64) {
    st.store.write(|d| {
        let g = match d.manual.iter_mut().find(|g| g.id == id) {
            Some(g) => g,
            None => d.meta.entry(id.to_string()).or_default(),
        };
        g.last_played = now_ms();
        g.playtime_sec += add_sec;
    });
}

fn dl_dir(app: &AppHandle, st: &AppState) -> String {
    let d = st.store.read(|d| d.settings.download_dir.clone());
    if !d.is_empty() { return d; }
    app.path().download_dir().map(|p| p.join("KovaTools")).unwrap_or_else(|_| "KovaTools".into()).to_string_lossy().to_string()
}
async fn save_torrents(st: &AppState) {
    if let Some(s) = st.torrents.snapshot().await { st.store.write(|d| d.torrents = s); }
}
fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") { let _ = w.show(); let _ = w.unminimize(); let _ = w.set_focus(); }
}

/* ---------- commands ---------- */
#[tauri::command]
async fn games_list(st: State<'_, AppState>, force: bool) -> Result<Vec<Game>, String> { Ok(list_games(&st, force).await) }

#[tauri::command]
fn games_add(st: State<'_, AppState>, game: Value) -> Value {
    match new_manual(&game) {
        Some(g) => { let v = serde_json::to_value(&g).unwrap_or(Value::Null); st.store.write(|d| d.manual.push(g)); v }
        None => Value::Null,
    }
}
#[tauri::command]
fn games_add_many(st: State<'_, AppState>, list: Vec<Value>) -> bool {
    st.store.write(|d| for v in &list { if let Some(g) = new_manual(v) { d.manual.push(g); } });
    true
}
#[tauri::command]
fn games_update(st: State<'_, AppState>, id: String, patch: Value) -> bool {
    st.store.write(|d| {
        if let Some(g) = d.manual.iter_mut().find(|g| g.id == id) { apply_patch(g, &patch); }
        else { apply_patch(d.meta.entry(id).or_default(), &patch); }
    });
    true
}
#[tauri::command]
fn games_remove(st: State<'_, AppState>, id: String) -> bool {
    st.store.write(|d| {
        if let Some(i) = d.manual.iter().position(|g| g.id == id) { d.manual.remove(i); }
        else if !d.hidden.contains(&id) { d.hidden.push(id); }
    });
    true
}

#[tauri::command]
async fn games_launch(app: AppHandle, st: State<'_, AppState>, id: String) -> Result<Value, String> {
    let Some(g) = list_games(&st, false).await.into_iter().find(|g| g.id == id) else { return Ok(json!({ "ok": false, "error": "NOT_FOUND" })) };
    let url = match g.source.as_str() {
        "steam" => Some(format!("steam://rungameid/{}", g.steam_app_id.clone().unwrap_or_default())),
        "epic" => Some(format!("com.epicgames.launcher://apps/{}?action=launch&silent=true", g.epic_app.clone().unwrap_or_default())),
        _ => None,
    };
    if let Some(u) = url {
        bump(&st, &id, 0.0);
        return Ok(match app.opener().open_url(u, None::<&str>) { Ok(_) => json!({ "ok": true }), Err(e) => json!({ "ok": false, "error": e.to_string() }) });
    }
    let p = std::path::Path::new(&g.path);
    if g.path.is_empty() || !p.exists() { return Ok(json!({ "ok": false, "error": "NO_FILE" })); }
    let mut cmd;
    let wrapper = split_args(&g.wrapper);
    if let Some(first) = wrapper.first() {
        cmd = Command::new(first);
        cmd.args(&wrapper[1..]).arg(&g.path).args(split_args(&g.args));
    } else {
        cmd = Command::new(&g.path);
        cmd.args(split_args(&g.args));
    }
    let cwd = if !g.cwd.is_empty() && std::path::Path::new(&g.cwd).is_dir() { std::path::PathBuf::from(&g.cwd) } else { p.parent().map(|x| x.to_path_buf()).unwrap_or_default() };
    cmd.current_dir(cwd);
    for (k, v) in parse_env(&g.env) { cmd.env(k, v); }
    let mut child = match cmd.spawn() { Ok(c) => c, Err(e) => return Ok(json!({ "ok": false, "error": e.to_string() })) };
    bump(&st, &id, 0.0);
    let (app2, started) = (app.clone(), Instant::now());
    std::thread::spawn(move || {
        let _ = child.wait();
        bump(&app2.state::<AppState>(), &id, started.elapsed().as_secs_f64());
        let _ = app2.emit("games-changed", ());
    });
    Ok(json!({ "ok": true }))
}

#[tauri::command]
async fn games_achievements(st: State<'_, AppState>, id: String) -> Result<Value, String> {
    let g = list_games(&st, false).await.into_iter().find(|g| g.id == id);
    let Some(app_id) = g.and_then(|g| g.steam_app_id) else { return Ok(json!({ "error": "NOT_STEAM" })) };
    let (key, sid) = st.store.read(|d| (d.settings.steam_api_key.clone(), d.settings.steam_id.clone()));
    Ok(steam::achievements(&app_id, &key, &sid).await)
}
#[tauri::command]
fn games_scan_folder(dir: String) -> Vec<Value> { scanners::scan_folder(&dir) }
#[tauri::command]
fn games_inspect(path: String) -> &'static str {
    let p = std::path::Path::new(&path);
    if path.to_lowercase().ends_with(".torrent") { "torrent" } else if p.is_dir() { "dir" } else if p.exists() { "file" } else { "none" }
}

#[tauri::command]
async fn pick(app: AppHandle, kind: String) -> Option<String> {
    let d = app.dialog().file();
    let r = match kind.as_str() {
        "folder" => d.blocking_pick_folder(),
        "image" => d.add_filter("Gambar", &["png", "jpg", "jpeg", "webp"]).blocking_pick_file(),
        "torrent" => d.add_filter("Torrent", &["torrent"]).blocking_pick_file(),
        "exe" => d.add_filter("Aplikasi", &["exe", "bat", "AppImage", "sh", "x86_64"]).blocking_pick_file(),
        _ => None,
    };
    r.and_then(|f| f.into_path().ok()).map(|p| p.to_string_lossy().to_string())
}
#[tauri::command]
fn open_external(app: AppHandle, url: String) {
    if url.starts_with("http://") || url.starts_with("https://") { let _ = app.opener().open_url(url, None::<&str>); }
}
#[tauri::command]
fn app_version(app: AppHandle) -> String { app.package_info().version.to_string() }

#[tauri::command]
fn settings_get(st: State<'_, AppState>) -> Value { st.store.read(|d| serde_json::to_value(&d.settings).unwrap_or_default()) }
#[tauri::command]
fn settings_set(app: AppHandle, st: State<'_, AppState>, patch: Value) -> Value {
    let s = st.store.write(|d| {
        let mut cur = serde_json::to_value(&d.settings).unwrap_or_default();
        if let (Some(o), Some(p)) = (cur.as_object_mut(), patch.as_object()) {
            for (k, v) in p { if o.contains_key(k) { o.insert(k.clone(), v.clone()); } }
        }
        if let Ok(s) = serde_json::from_value::<store::Settings>(cur) { d.settings = s; }
        d.settings.clone()
    });
    if patch.get("autoStart").is_some() {
        let al = app.autolaunch();
        let _ = if s.auto_start { al.enable() } else { al.disable() };
    }
    if patch.get("steamPath").is_some() || patch.get("steamApiKey").is_some() || patch.get("steamId").is_some() {
        *st.cache.lock().unwrap() = None;
        st.owned.lock().unwrap().0 = 0;
    }
    serde_json::to_value(s).unwrap_or_default()
}

#[tauri::command]
async fn torrent_add(app: AppHandle, st: State<'_, AppState>, input: String) -> Result<Value, String> {
    let dir = dl_dir(&app, &st);
    Ok(match st.torrents.add(input.trim(), &dir).await {
        Ok(h) => { save_torrents(&st).await; json!({ "hash": h }) }
        Err(e) => json!({ "error": e }),
    })
}
#[tauri::command]
async fn torrent_list(st: State<'_, AppState>) -> Result<Vec<Value>, String> { Ok(st.torrents.list().await) }
#[tauri::command]
async fn torrent_pause(st: State<'_, AppState>, hash: String) -> Result<(), String> { st.torrents.pause(&hash).await; Ok(()) }
#[tauri::command]
async fn torrent_resume(st: State<'_, AppState>, hash: String) -> Result<(), String> { st.torrents.resume(&hash).await; Ok(()) }
#[tauri::command]
async fn torrent_remove(st: State<'_, AppState>, hash: String, files: bool) -> Result<bool, String> {
    st.torrents.remove(&hash, files).await;
    save_torrents(&st).await;
    Ok(true)
}
#[tauri::command]
async fn torrent_to_library(st: State<'_, AppState>, hash: String) -> Result<Value, String> {
    let Some((name, path)) = st.torrents.library_info(&hash).await else { return Ok(json!({ "error": "NO_EXE" })) };
    Ok(match new_manual(&json!({ "name": name, "path": path })) {
        Some(g) => { let v = serde_json::to_value(&g).unwrap_or_default(); st.store.write(|d| d.manual.push(g)); json!({ "game": v }) }
        None => json!({ "error": "NO_EXE" }),
    })
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, None))
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let st = window.app_handle().state::<AppState>();
                if st.store.read(|d| d.settings.close_to_tray) { api.prevent_close(); let _ = window.hide(); }
            }
        })
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir).ok();
            app.manage(AppState {
                store: Store::load(dir.join("kovatools.json")),
                torrents: Default::default(),
                cache: Mutex::new(None),
                owned: Mutex::new((0, HashMap::new())),
            });
            let show = MenuItem::with_id(app, "show", "Buka KovaTools", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Keluar", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show, &quit])?;
            let mut tray = TrayIconBuilder::new().tooltip("KovaTools").menu(&menu)
                .on_menu_event(|app, ev| match ev.id.as_ref() { "show" => show_main(app), "quit" => app.exit(0), _ => {} })
                .on_tray_icon_event(|tray, ev| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = ev { show_main(tray.app_handle()); }
                });
            if let Some(icon) = app.default_window_icon() { tray = tray.icon(icon.clone()); }
            tray.build(app)?;

            let h = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let st = h.state::<AppState>();
                let saved = st.store.read(|d| d.torrents.clone());
                for t in saved {
                    let dir = if t.path.is_empty() { dl_dir(&h, &st) } else { t.path.clone() };
                    if let Ok(hash) = st.torrents.add(&t.magnet, &dir).await {
                        if t.paused && !hash.is_empty() { st.torrents.pause(&hash).await; }
                    }
                }
                loop {
                    tokio::time::sleep(Duration::from_secs(10)).await;
                    save_torrents(&st).await;
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            games_list, games_add, games_add_many, games_update, games_remove, games_launch, games_achievements,
            games_scan_folder, games_inspect, pick, open_external, app_version, settings_get, settings_set,
            torrent_add, torrent_list, torrent_pause, torrent_resume, torrent_remove, torrent_to_library
        ])
        .run(tauri::generate_context!())
        .expect("KovaTools gagal dijalankan");
}
