// this is api access and distribute Section! :)
// if have a lot of error, please check the src/models.rs and src/api.rs ,or-- read tests/api.re!!
// error read README_errors.md, please!!!
// have a good time! :) 

#[path = "models.rs"]
mod models;
use models::{Match, MatchList, GameCache};
// if you want to use conrrent fetching, please use the tokio::spawn and async move{} to wrap the code, and use join!() to wait for all tasks to finish, or use tokio::task::spawn_blocking() to run blocking code in a separate thread.
// you can refernce to tests/api.rs, tho is a original code. (⁠*⁠´⁠ω⁠｀⁠*⁠)
// use std::collections::HashMap; // if you want use.
use std::time::{SystemTime,UNIX_EPOCH};
use tokio::fs;

pub async fn valorant_api() -> Result<(),Box<dyn std::error::Error>>{
    let token = "xwB7u99V3i0T0vwPQSbinAP5dYa3Oo6vLxyLQDcDP1OmOtjiLP8";
    let url = format!("https://api.pandascore.co/valorant/matches/?token={}", token);

    println!("Loading information...");

    let response = reqwest::get(&url).await?;

    if !response.status().is_success(){
        return Err(format!("Loading error: {}",response.status()).into());
    }

    let all_matches: MatchList = response.json().await?;
    println!("{} schedules detected!",all_matches.len());

    let matches: Vec<Match> = all_matches;
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let game_slug = "valorant";
    let mut write_tasks = Vec::new();
    println!("Start distributing and organizing...");


    let cache_data = GameCache {
        last_updated: now,
        matches,
    };
    
        let file_path = format!("./cache_{}.json",game_slug);
        let temp_path = format!("{}.tmp", file_path);

        let task = tokio::spawn(async move{
            if let Ok(json_str) = serde_json::to_string_pretty(&cache_data){
                if fs::write(&temp_path,&json_str).await.is_ok(){
                    if fs::rename(&temp_path,&file_path).await.is_ok(){
                        println!("{} OK! :) {} for cache({} match)",game_slug,game_slug,cache_data.matches.len());
                    }
                }
            }
        }); 
        write_tasks.push(task);
    
    for task in write_tasks {
        let _ = task.await;
    }

    println!("valorant cache Ok!");
    Ok(())
    
}

pub async fn lol_api() -> Result<(),Box<dyn std::error::Error>>{
    let token = "xwB7u99V3i0T0vwPQSbinAP5dYa3Oo6vLxyLQDcDP1OmOtjiLP8";
    let url = format!("https://api.pandascore.co/lol/matches/?token={}", token);

    println!("Loading information...");

    let response = reqwest::get(&url).await?;

    if !response.status().is_success(){
        return Err(format!("Loading error: {}",response.status()).into());
    }

    let all_matches: MatchList = response.json().await?;
    println!("{} schedules detected!",all_matches.len());

    let matches: Vec<Match> = all_matches;
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let game_slug = "league-of-legends";
    let mut write_tasks = Vec::new();
    println!("Start distributing and organizing...");


    let cache_data = GameCache {
        last_updated: now,
        matches,
    };
    
        let file_path = format!("./cache_{}.json",game_slug);
        let temp_path = format!("{}.tmp", file_path);

        let task = tokio::spawn(async move{
            if let Ok(json_str) = serde_json::to_string_pretty(&cache_data){
                if fs::write(&temp_path,&json_str).await.is_ok(){
                    if fs::rename(&temp_path,&file_path).await.is_ok(){
                        println!("{} OK! :) {} for cache({} match)",game_slug,game_slug,cache_data.matches.len());
                    }
                }
            }
        }); 
        write_tasks.push(task);
    
    for task in write_tasks {
        let _ = task.await;
    }

    println!("lol cache Ok!");
    Ok(())
    
}

pub async fn csgo_api() -> Result<(),Box<dyn std::error::Error>>{
    let token = "xwB7u99V3i0T0vwPQSbinAP5dYa3Oo6vLxyLQDcDP1OmOtjiLP8";
    let url = format!("https://api.pandascore.co/csgo/matches/?token={}", token);

    println!("Loading information...");

    let response = reqwest::get(&url).await?;

    if !response.status().is_success(){
        return Err(format!("Loading error: {}",response.status()).into());
    }

    let all_matches: MatchList = response.json().await?;
    println!("{} schedules detected!",all_matches.len());

    let matches: Vec<Match> = all_matches;
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let game_slug = "cs-go";
    let mut write_tasks = Vec::new();
    println!("Start distributing and organizing...");


    let cache_data = GameCache {
        last_updated: now,
        matches,
    };
    
        let file_path = format!("./cache_{}.json",game_slug);
        let temp_path = format!("{}.tmp", file_path);

        let task = tokio::spawn(async move{
            if let Ok(json_str) = serde_json::to_string_pretty(&cache_data){
                if fs::write(&temp_path,&json_str).await.is_ok(){
                    if fs::rename(&temp_path,&file_path).await.is_ok(){
                        println!("{} OK! :) {} for cache({} match)",game_slug,game_slug,cache_data.matches.len());
                    }
                }
            }
        }); 
        write_tasks.push(task);
    
    for task in write_tasks {
        let _ = task.await;
    }

    println!("csgo cache Ok!");
    Ok(())
    
}

pub async fn dota2_api() -> Result<(),Box<dyn std::error::Error>>{
    let token = "xwB7u99V3i0T0vwPQSbinAP5dYa3Oo6vLxyLQDcDP1OmOtjiLP8";
    let url = format!("https://api.pandascore.co/dota2/matches/?token={}", token);

    println!("Loading information...");

    let response = reqwest::get(&url).await?;

    if !response.status().is_success(){
        return Err(format!("Loading error: {}",response.status()).into());
    }

    let all_matches: MatchList = response.json().await?;
    println!("{} schedules detected!",all_matches.len());

    let matches: Vec<Match> = all_matches;
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let game_slug = "dota-2";
    let mut write_tasks = Vec::new();
    println!("Start distributing and organizing...");


    let cache_data = GameCache {
        last_updated: now,
        matches,
    };
    
        let file_path = format!("./cache_{}.json",game_slug);
        let temp_path = format!("{}.tmp", file_path);

        let task = tokio::spawn(async move{
            if let Ok(json_str) = serde_json::to_string_pretty(&cache_data){
                if fs::write(&temp_path,&json_str).await.is_ok(){
                    if fs::rename(&temp_path,&file_path).await.is_ok(){
                        println!("{} OK! :) {} for cache({} match)",game_slug,game_slug,cache_data.matches.len());
                    }
                }
            }
        }); 
        write_tasks.push(task);
    
    for task in write_tasks {
        let _ = task.await;
    }

    println!("valorant cache Ok!");
    Ok(())
    
}
