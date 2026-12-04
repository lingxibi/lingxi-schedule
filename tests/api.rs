// this rs is a test file and a init file for the api.rs
// a lot of code is debug use and deprecated 
// if can't use or error for src/api, this file can be used to test and debug the api.rs(tips: have some error code :) !) 

/*#[path = "models.rs"]
mod models;
use models::{Match, MatchList, GameCache};
use std::collections::HashMap;
use std::time::{SystemTime,UNIX_EPOCH};
use tokio::fs;

pub async fn api() -> Result<(),Box<dyn std::error::Error>>{
    let token = "xwB7u99V3i0T0vwPQSbinAP5dYa3Oo6vLxyLQDcDP1OmOtjiLP8";
    let url = format!("https://api.pandascore.co/matches?token={}&per_page=500", token);

    println!("Loading information...");

    let response = reqwest::get(&url).await?;

    if !response.status().is_success(){
        return Err(format!("Loading error: {}",response.status()).into());
    }

    let all_matches: MatchList = response.json().await?;
    println!("{} schedules detected!",all_matches.len());
    println!("Start distributing and organizing...");

    let games = ["dota-2","league-of-legends","cs-go","valorant"];
    let mut buckets: HashMap<String,Vec<Match>> = HashMap::new();

    for game in games {
        buckets.insert(game.to_string(), Vec::new());
    }

    for m in all_matches {
        let game_slug = &m.videogame.slug;
        if buckets.contains_key(game_slug){
            buckets.get_mut(game_slug).unwrap().push(m);
        }
    }

    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();

    let mut write_tasks = vec![];

    for (game_slug,matches)in buckets {
        let cache_data = GameCache {
            last_updated: now,
            matches: matches.clone(),
        };
    
        let file_path = format!("./cache_{}.json",game_slug);
        let temp_path = format!("{}.tmp", file_path);

        let task = tokio::spawn(async move{
            if let Ok(json_str) = serde_json::to_string_pretty(&cache_data){
                if fs::write(&temp_path,&json_str).await.is_ok(){
                    if fs::rename(&temp_path,&file_path).await.is_ok(){
                        println!("OK! :) {} for cache({} match)",game_slug,cache_data.matches.len());
                    }
                }
            }
        }); 
        write_tasks.push(task);
    }
    for task in write_tasks {
        let _ = task.await;
    }

    println!("cache Ok!");
    Ok(())
    
}*/