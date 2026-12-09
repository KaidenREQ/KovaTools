use crate::scanners;
use crate::store::TorrentSave;
use librqbit::api::TorrentIdOrHash;
use librqbit::{AddTorrent, AddTorrentOptions, AddTorrentResponse, Session};
use serde_json::{json, Value};
use std::{collections::{HashMap, HashSet}, path::{Path, PathBuf}, sync::{Arc, Mutex}, time::Duration};
use tokio::sync::OnceCell;

#[derive(Default)]
pub struct Torrents {
    session: OnceCell<Arc<Session>>,
    dirs: Arc<Mutex<HashMap<String, String>>>,
    paused: Mutex<HashSet<String>>,
}

async fn do_add(s: Arc<Session>, input: String, dir: String, dirs: Arc<Mutex<HashMap<String, String>>>) -> Result<String, String> {
    let add = if input.starts_with("magnet:") || input.starts_with("http") {
        AddTorrent::from_url(input)
    } else {
        AddTorrent::from_bytes(std::fs::read(&input).map_err(|e| e.to_string())?)
    };
    let opts = AddTorrentOptions { overwrite: true, output_folder: Some(dir.clone()), ..Default::default() };
    match s.add_torrent(add, Some(opts)).await.map_err(|e| e.to_string())? {
        AddTorrentResponse::Added(_, h) | AddTorrentResponse::AlreadyManaged(_, h) => {
            let hash = h.info_hash().as_string();
            dirs.lock().unwrap().insert(hash.clone(), dir);
            Ok(hash)
        }
        _ => Err("LIST_ONLY".into()),
    }
}

impl Torrents {
    pub async fn add(&self, input: &str, dir: &str) -> Result<String, String> {
        std::fs::create_dir_all(dir).ok();
        let s = self
            .session
            .get_or_try_init(|| async { Session::new(PathBuf::from(dir)).await.map_err(|e| e.to_string()) })
            .await?
            .clone();
        let (tx, rx) = tokio::sync::oneshot::channel();
        let (input, dir, dirs) = (input.to_string(), dir.to_string(), self.dirs.clone());
        tauri::async_runtime::spawn(async move {
            let _ = tx.send(do_add(s, input, dir, dirs).await);
        });
        match tokio::time::timeout(Duration::from_secs(3), rx).await {
            Ok(Ok(r)) => r,
            _ => Ok(String::new()),
        }
    }

    pub async fn list(&self) -> Vec<Value> {
        let Some(s) = self.session.get() else { return vec![] };
        let hs = s.with_torrents(|it| it.map(|(_, h)| h.clone()).collect::<Vec<_>>());
        let paused = self.paused.lock().unwrap().clone();
        let dirs = self.dirs.lock().unwrap().clone();
        hs.into_iter().map(|h| {
            let st = h.stats();
            let hash = h.info_hash().as_string();
            let name = h.name().unwrap_or_else(|| hash.clone());
            let live = st.live.as_ref();
            let down = live.map(|l| l.download_speed.mbps * 1048576.0).unwrap_or(0.0);
            let up = live.map(|l| l.upload_speed.mbps * 1048576.0).unwrap_or(0.0);
            let eta = live.and_then(|l| l.time_remaining.as_ref()).and_then(|d| serde_json::to_value(d).ok()).and_then(|v| v["duration"]["secs"].as_u64()).map(|s| s * 1000);
            let progress = if st.total_bytes > 0 { st.progress_bytes as f64 / st.total_bytes as f64 } else { 0.0 };
            json!({ "hash": hash, "name": name, "progress": progress, "down": down, "up": up, "peers": 0,
                "eta": eta, "done": st.finished, "paused": paused.contains(&hash),
                "size": st.total_bytes, "downloaded": st.progress_bytes, "path": dirs.get(&hash) })
        }).collect()
    }

    pub async fn pause(&self, hash: &str) {
        let Some(s) = self.session.get() else { return };
        let h = s.with_torrents(|it| it.filter(|(_, h)| h.info_hash().as_string() == hash).map(|(_, h)| h.clone()).next());
        if let Some(h) = h {
            let _ = s.pause(&h).await;
            self.paused.lock().unwrap().insert(hash.to_string());
        }
    }

    pub async fn resume(&self, hash: &str) {
        let Some(s) = self.session.get() else { return };
        let h = s.with_torrents(|it| it.filter(|(_, h)| h.info_hash().as_string() == hash).map(|(_, h)| h.clone()).next());
        if let Some(h) = h {
            let _ = s.unpause(&h).await;
            self.paused.lock().unwrap().remove(hash);
        }
    }

    pub async fn remove(&self, hash: &str, files: bool) {
        let Some(s) = self.session.get() else { return };
        let id = s.with_torrents(|it| it.filter(|(_, h)| h.info_hash().as_string() == hash).map(|(id, _)| id).next());
        if let Some(id) = id {
            let _ = s.delete(TorrentIdOrHash::Id(id), files).await;
        }
        self.paused.lock().unwrap().remove(hash);
        self.dirs.lock().unwrap().remove(hash);
    }

    pub async fn snapshot(&self) -> Option<Vec<TorrentSave>> {
        self.session.get()?;
        let paused = self.paused.lock().unwrap().clone();
        let dirs = self.dirs.lock().unwrap().clone();
        Some(self.list().await.iter().filter_map(|t| {
            let hash = t["hash"].as_str()?.to_string();
            Some(TorrentSave { magnet: format!("magnet:?xt=urn:btih:{hash}"), path: dirs.get(&hash).cloned().unwrap_or_default(), paused: paused.contains(&hash) })
        }).collect())
    }

    pub async fn library_info(&self, hash: &str) -> Option<(String, String)> {
        let t = self.list().await.into_iter().find(|t| t["hash"].as_str() == Some(hash))?;
        let name = t["name"].as_str()?.to_string();
        let dir = t["path"].as_str()?.to_string();
        let root = Path::new(&dir).join(&name);
        let exe = if root.is_dir() { scanners::best_exe(&root, 3)? } else { root };
        Some((name, exe.to_string_lossy().to_string()))
    }
}
