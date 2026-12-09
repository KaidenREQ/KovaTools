use serde_json::{json, Value};
use std::{collections::HashMap, time::Duration};

fn client() -> reqwest::Client {
    reqwest::Client::builder().timeout(Duration::from_secs(10)).build().unwrap()
}

pub async fn achievements(app: &str, key: &str, sid: &str) -> Value {
    if key.is_empty() || sid.is_empty() { return json!({ "error": "NO_KEY" }); }
    let url = format!("https://api.steampowered.com/ISteamUserStats/GetPlayerAchievements/v0001/?appid={app}&key={key}&steamid={sid}&l=english");
    let j: Value = match client().get(url).send().await {
        Ok(r) => match r.json().await { Ok(j) => j, Err(_) => return json!({ "error": "FAILED" }) },
        Err(_) => return json!({ "error": "NETWORK" }),
    };
    let ps = &j["playerstats"];
    if ps["success"].as_bool() != Some(true) { return json!({ "error": ps["error"].as_str().unwrap_or("FAILED") }); }
    let list: Vec<Value> = ps["achievements"].as_array().map(|a| a.iter().map(|x| {
        let api = x["apiname"].as_str().unwrap_or("");
        json!({ "id": api, "name": x["name"].as_str().unwrap_or(api), "desc": x["description"].as_str().unwrap_or(""),
            "done": x["achieved"].as_i64().unwrap_or(0) == 1, "time": x["unlocktime"].as_u64().unwrap_or(0) })
    }).collect()).unwrap_or_default();
    json!({ "list": list })
}

pub async fn owned(key: &str, sid: &str) -> HashMap<String, u64> {
    let url = format!("https://api.steampowered.com/IPlayerService/GetOwnedGames/v1/?key={key}&steamid={sid}&include_played_free_games=1&format=json");
    let mut m = HashMap::new();
    if let Ok(r) = client().get(url).send().await {
        if let Ok(j) = r.json::<Value>().await {
            if let Some(a) = j["response"]["games"].as_array() {
                for g in a { m.insert(g["appid"].to_string(), g["playtime_forever"].as_u64().unwrap_or(0)); }
            }
        }
    }
    m
}
