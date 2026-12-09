use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, path::PathBuf, sync::Mutex};

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct Game {
    pub id: String,
    pub source: String,
    pub name: String,
    pub steam_app_id: Option<String>,
    pub epic_app: Option<String>,
    pub install_dir: Option<String>,
    pub path: String,
    pub args: String,
    pub env: String,
    pub wrapper: String,
    pub cwd: String,
    pub cover: String,
    pub favorite: bool,
    pub playtime_sec: f64,
    pub last_played: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub lang: String,
    pub close_to_tray: bool,
    pub auto_start: bool,
    pub download_dir: String,
    pub steam_path: String,
    pub steam_api_key: String,
    pub steam_id: String,
}
impl Default for Settings {
    fn default() -> Self {
        Self { lang: "id".into(), close_to_tray: true, auto_start: false, download_dir: String::new(),
            steam_path: String::new(), steam_api_key: String::new(), steam_id: String::new() }
    }
}

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct TorrentSave {
    pub magnet: String,
    pub path: String,
    pub paused: bool,
}

#[derive(Serialize, Deserialize, Default, Debug)]
#[serde(default)]
pub struct Data {
    pub settings: Settings,
    pub manual: Vec<Game>,
    pub meta: HashMap<String, Game>,
    pub hidden: Vec<String>,
    pub torrents: Vec<TorrentSave>,
}

pub struct Store {
    data: Mutex<Data>,
    file: PathBuf,
}

impl Store {
    pub fn load(file: PathBuf) -> Self {
        let data = fs::read_to_string(&file).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        Self { data: Mutex::new(data), file }
    }
    pub fn read<R>(&self, f: impl FnOnce(&Data) -> R) -> R {
        f(&self.data.lock().unwrap())
    }
    pub fn write<R>(&self, f: impl FnOnce(&mut Data) -> R) -> R {
        let mut g = self.data.lock().unwrap();
        let r = f(&mut g);
        let _ = fs::write(&self.file, serde_json::to_string_pretty(&*g).unwrap_or_default());
        r
    }
}
