use crate::models::{Apperror, GameCache, matchs::MatchUI};
use std::io;
use tokio::fs;
pub mod ui;

pub async fn clients() -> Result<(), Apperror> {
    let mut game = String::new();

    println!("what games?");
    io::stdin().read_line(&mut game).expect("error!!!");
    let game = game.trim();

    let path = format!("src/json/{}.json", game);
    let fs = fs::read_to_string(path)
        .await
        .map_err(|e| Apperror::write(&game, e))?;

    let matche: GameCache = serde_json::from_str(&fs).map_err(|e| Apperror::json(&game, e))?;

    for m in &matche.matches {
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

impl RawMatch {
    pub fn formats(&self) -> MatchUI {
        let s0 =self.results.get(0).map(|r| r.score).unwrap_or(0);
        let s1 =self.results.get(1).map(|r| r.score).unwrap_or(0);

        let s0 =self.opponents.get(0).map(|x| &x.opponent);
        let s0 =self.opponents.get(1).map(|x| &x.opponent);
    }
}