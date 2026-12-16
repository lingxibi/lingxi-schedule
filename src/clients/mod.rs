use crate::models::Apperror;
use crate::models::matchs::MatchList;
use reqwest::Client;
use std::io;
pub mod ui;

pub async fn clients() -> Result<(), Apperror> {
    let client = Client::new();
    let token = "xwB7u99V3i0T0vwPQSbinAP5dYa3Oo6vLxyLQDcDP1OmOtjiLP8";
    let mut game = String::new();

    println!("what games?");
    io::stdin().read_line(&mut game).expect("error!!!");

    let url = format!(
        "https://api.pandascore.co/{}/matches/?token={}",
        game, token
    );

    let res = client
        .get(url)
        .send()
        .await
        .map_err(|source| Apperror::ClientFalied {
            game: game.to_string(),
            source,
        })?;

    let status = res.status();
    if !status.is_success() {
        return Err(Apperror::ApiStatusError {
            game: game.to_string(),
            status,
        });
    }

    let body = res.text().await.map_err(|source| Apperror::ClientFalied {
        game: game.to_string(),
        source,
    })?;

    let matches: MatchList = serde_json::from_str(&body).map_err(|source| Apperror::JsonError {
        game: game.to_string(),
        source,
    })?;

    println!("{} matches in {}:", matches.len(), game);
    for m in &matches {
        println!("*************************");
        println!("id: {}", m.id);
        println!("name: {}", m.name);
        println!("status: {}", m.status);
        println!("competition format: {}", m.match_type);
        println!("match number: {}", m.number_of_games);
        //println!("match time: {}", m.scheduled_at);
    }
    Ok(())
}
