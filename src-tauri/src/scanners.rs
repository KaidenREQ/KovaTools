use crate::store::Game;
use regex::Regex;
use std::{collections::HashMap, fs, path::{Path, PathBuf}};

fn skip_name(n: &str) -> bool {
    n.starts_with("Proton") || n.starts_with("Steam Linux Runtime") || n.starts_with("Steamworks")
}

pub fn steam(custom: &str) -> Vec<Game> {
    let mut roots: Vec<PathBuf> = vec![];
    if !custom.is_empty() { roots.push(PathBuf::from(custom)); }
    #[cfg(windows)]
    for k in ["ProgramFiles(x86)", "ProgramFiles"] {
        if let Ok(p) = std::env::var(k) { roots.push(PathBuf::from(p).join("Steam")); }
    }
    #[cfg(not(windows))]
    if let Some(h) = std::env::var_os("HOME") {
        let h = PathBuf::from(h);
        roots.push(h.join(".steam/steam"));
        roots.push(h.join(".local/share/Steam"));
        roots.push(h.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"));
    }
    let path_re = Regex::new(r#""path"\s+"([^"]+)""#).unwrap();
    let mut libs: Vec<PathBuf> = vec![];
    for r in roots {
        if !r.join("steamapps").is_dir() { continue; }
        if !libs.contains(&r) { libs.push(r.clone()); }
        if let Ok(t) = fs::read_to_string(r.join("steamapps").join("libraryfolders.vdf")) {
            for c in path_re.captures_iter(&t) {
                let p = PathBuf::from(c[1].replace("\\\\", "\\"));
                if !libs.contains(&p) { libs.push(p); }
            }
        }
    }
    let id_re = Regex::new(r#""appid"\s+"(\d+)""#).unwrap();
    let name_re = Regex::new(r#""name"\s+"([^"]+)""#).unwrap();
    let dir_re = Regex::new(r#""installdir"\s+"([^"]+)""#).unwrap();
    let mut games: HashMap<String, Game> = HashMap::new();
    for lib in libs {
        let dir = lib.join("steamapps");
        let Ok(rd) = fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let fname = e.file_name().to_string_lossy().to_string();
            if !(fname.starts_with("appmanifest_") && fname.ends_with(".acf")) { continue; }
            let Ok(t) = fs::read_to_string(e.path()) else { continue };
            let (Some(id), Some(name)) = (id_re.captures(&t), name_re.captures(&t)) else { continue };
            let (id, name) = (id[1].to_string(), name[1].to_string());
            if skip_name(&name) { continue; }
            let inst = dir_re.captures(&t).map(|c| c[1].to_string()).unwrap_or_default();
            games.insert(id.clone(), Game {
                id: format!("steam:{id}"), source: "steam".into(), name, steam_app_id: Some(id),
                install_dir: Some(dir.join("common").join(inst).to_string_lossy().to_string()), ..Default::default()
            });
        }
    }
    games.into_values().collect()
}

#[cfg(windows)]
pub fn epic() -> Vec<Game> {
    let base = std::env::var("ProgramData").unwrap_or_else(|_| "C:\\ProgramData".into());
    let dir = Path::new(&base).join("Epic").join("EpicGamesLauncher").join("Data").join("Manifests");
    let Ok(rd) = fs::read_dir(dir) else { return vec![] };
    let mut out = vec![];
    for e in rd.flatten() {
        if e.path().extension().and_then(|x| x.to_str()) != Some("item") { continue; }
        let Ok(t) = fs::read_to_string(e.path()) else { continue };
        let Ok(j) = serde_json::from_str::<serde_json::Value>(&t) else { continue };
        let (Some(app), Some(name), Some(loc)) = (j["AppName"].as_str(), j["DisplayName"].as_str(), j["InstallLocation"].as_str()) else { continue };
        out.push(Game { id: format!("epic:{app}"), source: "epic".into(), name: name.into(),
            epic_app: Some(app.into()), install_dir: Some(loc.into()), ..Default::default() });
    }
    out
}
#[cfg(not(windows))]
pub fn epic() -> Vec<Game> { vec![] }

fn is_exe(name: &str) -> bool {
    let n = name.to_lowercase();
    if cfg!(windows) { n.ends_with(".exe") } else { n.ends_with(".exe") || n.ends_with(".appimage") || n.ends_with(".sh") || n.ends_with(".x86_64") }
}
fn bad_exe(name: &str) -> bool {
    let n = name.to_lowercase();
    ["unins", "uninstall", "crash", "redist", "dxsetup", "dotnet", "setup", "helper", "updater", "oalinst", "cefsharp"].iter().any(|b| n.contains(b))
}
fn bad_dir(name: &str) -> bool {
    let n = name.to_lowercase();
    n.starts_with('.') || n.starts_with("redist") || n.starts_with("_redist") || n.starts_with("directx") || n.starts_with("vcredist") || n.starts_with("__installer")
}
fn walk(dir: &Path, depth: u32, out: &mut Vec<(PathBuf, u64)>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        let name = e.file_name().to_string_lossy().to_string();
        if p.is_dir() {
            if depth > 0 && !bad_dir(&name) { walk(&p, depth - 1, out); }
        } else if is_exe(&name) && !bad_exe(&name) {
            if let Ok(m) = e.metadata() { out.push((p, m.len())); }
        }
    }
}
pub fn best_exe(dir: &Path, depth: u32) -> Option<PathBuf> {
    let mut out = vec![];
    walk(dir, depth, &mut out);
    out.sort_by(|a, b| b.1.cmp(&a.1));
    out.into_iter().next().map(|x| x.0)
}
pub fn scan_folder(root: &str) -> Vec<serde_json::Value> {
    let root = Path::new(root);
    let mut res = vec![];
    if let Some(p) = best_exe(root, 0) {
        let n = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        res.push(serde_json::json!({ "name": n, "path": p.to_string_lossy() }));
    }
    let Ok(rd) = fs::read_dir(root) else { return res };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if !e.path().is_dir() || name.starts_with('.') { continue; }
        if let Some(p) = best_exe(&e.path(), 2) {
            res.push(serde_json::json!({ "name": name, "path": p.to_string_lossy() }));
        }
    }
    res
}
