// json oranize.

use std::fs;
use std::io;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use time::macros::format_description;
use lingxi_schedule::models::GameCache;

pub fn read_json(game_slug:&str) -> Option<GameCache> {
    let file_path = format!("src/json/{}.json", game_slug);

    if let Ok(content) = fs::read_to_string(&file_path) {
        match serde_json::from_str::<GameCache>(&content) {
            Ok(game_cache) => Some(game_cache),
            Err(e) => {
                eprintln!("read {} is error: {}!!!",file_path,e);
                None
            }
        }
    }else {
        eprintln!("read {} is error: {}!!!",file_path,"file is not found :(");
        None
    } 
}

pub fn print_matches(){
    let mut game = String::new();
    println!("Please enter the game slug (e.g., 'valorant', 'lol', 'dota2', 'csgo'):");

    io::stdin()
        .read_line(&mut game)
        .expect("Failed to read input");

    let game_slug = game.trim();

    if let Some(cache) = read_json(game_slug) {
        println!("have {} matches in {}:", game.to_uppercase(),cache.matches.len());
        println!("----------------------------------------");
        for m in cache.matches.iter().take(cache.matches.len()) {
            println!("Match ID: {}", m.id);
            let time_str = if let Some(begin_at) = &m.begin_at {
                let fmt = format_description!("[year]year [month]month [day] [hour]:[minute]:[second]");
                match OffsetDateTime::parse(begin_at, &Rfc3339) {
                    Ok(dt) => dt.format(&fmt).unwrap_or_else(|_| "Invalid date".to_string()),
                    Err(_) => "Invalid date".to_string(),
                }
            } else {
                "TBD".to_string()
            };
            println!("{}", time_str);
        }
        println!("input the match id to see the match details:");
        let mut id = String::new();
        io::stdin()
            .read_line(&mut id)
            .expect("Failed to read input");
        if let Some(m) = cache.matches.iter().find(|m| m.id.to_string() == id.trim()) {
            println!("Match ID: {}", m.id);
            println!("Match Name: {}", m.name);
            println!("Match Slug: {}", m.slug);
            println!("Match Status: {}", m.status);
            println!("Match Type: {}", m.match_type);
            println!("Number of Games: {}", m.number_of_games);
            println!("Scheduled At: {:?}", m.scheduled_at);
            println!("Begin At: {:?}", m.begin_at);
            println!("End At: {:?}", m.end_at);
            println!("Original Scheduled At: {:?}", m.original_scheduled_at);
            println!("Modified At: {:?}", m.modified_at);
            println!("Forfeit: {}", m.forfeit);
            println!("Draw: {}", m.draw);
            println!("Rescheduled: {}", m.rescheduled);
            println!("Detailed Stats: {}", m.detailed_stats);
            println!("Tournament ID: {}", m.tournament_id);
            println!("Serie ID: {}", m.serie_id);
            println!("League ID: {}", m.league_id);
            println!("Winner ID: {:?}", m.winner_id);
            println!("Winner Type: {:?}", m.winner_type);
            println!("Game Advantage: {:?}", m.game_advantage);
        } else {
            eprintln!("No match found with ID {}.", id.trim());
        }
    }

}


