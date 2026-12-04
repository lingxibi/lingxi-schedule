#[path = "models.rs"]
mod models;

use models::{Match, MatchList, GameCache};
use std::time::{SystemTime,UNIX_EPOCH};
use tokio::fs;

pub async fn api() -> Result<(), Box<dyn std::error::Error>> {
    let token = "xwB7u99V3i0T0vwPQSbinAP5dYa3Oo6vLxyLQDcDP1OmOtjiLP8";
    let url_games = ["valorant", "dota2", "lol", "csgo"];
    let mut failed = Vec::new();
    for game in url_games {
        let url = format!("https://api.pandascore.co/{}/matches/?token={}", game, token);

        println!("Loading information...");

        let response = reqwest::get(&url).await?;

        if !response.status().is_success(){
            eprintln!("Loading error for {}: {}", game, response.status());
            failed.push(game);
            continue;
        }

        let matches: MatchList = response.json().await?;

        let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
        let caches = GameCache {last_updated: now, matches};
        let json = serde_json::to_string(&caches)?;

        fs::write(format!("cache_{}.json",game),json).await?;

        println!("{} Ok! :{} match",game, caches.matches.len());
    }
    if !failed.is_empty() {
        return Err(format!("loading failed for: {:?}", failed).into());
    }
    println!("Cache is ok!");
    Ok(())
}