use crate::models::Apperror;
use crate::models::matchs::GameCache;
use crate::models::matchs::MatchList;
use reqwest::Client;
use time::OffsetDateTime;
//use tokio::fs;

pub async fn clients_cache() -> Result<(), Apperror> {
    let client = Client::new();
    let token = "xwB7u99V3i0T0vwPQSbinAP5dYa3Oo6vLxyLQDcDP1OmOtjiLP8";
    let games = ["lol", "dota2", "csgo", "valorant"];
    let mut game_nember = 0;
    while game_nember <= 3 {
        let game = games[game_nember];
        let url = format!("https://api.pandascore.co/{}/matches?token={}", game, token);
        let get = client
            .get(&url)
            .send()
            .await
            .map_err(|e| Apperror::client(&game, e))?;
        let status = get.status();
        println!("cacheing...");
        if !status.is_success() {
            return Err(Apperror::status(&game, status));
        }
        let body = get.text().await.map_err(|e| Apperror::client(&game, e))?;
        let matches: MatchList =
            serde_json::from_str(&body).map_err(|e| Apperror::json(&game, e))?;
        let now = OffsetDateTime::now_utc().unix_timestamp();
        let caches = GameCache {
            last_updated: now,
            matches,
        };
        let json = serde_json::to_string(&caches).map_err(|e| Apperror::json(&game, e))?;
        println!("write");
        tokio::fs::write(format!("src/json/{}.json", game), &json)
            .await
            .map_err(|e| Apperror::write(&game, e))?;
        game_nember += 1
    }
    Ok(())
}
