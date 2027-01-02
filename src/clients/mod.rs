use crate::models::{Apperror, GameCache, matchs::Match,matchs::MatchUI};
use std::io;
use slint::format;
use tokio::fs;
pub mod ui;



impl Match {
    pub fn formats(&self) -> MatchUI {
        let s0 = self.results.get(0).map(|r| r.score).unwrap_or(0);
        let s1 = self.results.get(1).map(|r| r.score).unwrap_or(0);

        let o0 = self.opponents.get(0).map(|x| &x.opponent);
        let o1 = self.opponents.get(1).map(|x| &x.opponent);    

        let team_a = o0
            .and_then(|o| o.acronym.clone().filter(|a| !a.is_empty()))
            .unwrap_or_else(|| o0.map(|o| o.name.clone()).unwrap_or_default());
        let team_b = o1
            .and_then(|o| o.acronym.clone().filter(|a| !a.is_empty()))
            .unwrap_or_else(|| o1.map(|o| o.name.clone()).unwrap_or_default());

        let stream_url = self
            .streams_list
            .iter()
            .find(|s| s.main && s.official)
            .or_else(|| self.streams_list.iter().find(|s| s.main))
            .or_else(|| self.streams_list.first())
            .and_then(|s| s.raw_url.clone())
            .unwrap_or_default();

        let time_text = match self.status.as_str() {
            "running" => "running".to_string(),
            "finished" => "finished".to_string(),
            "canceled" => "canceled".to_string(),
            _ => self.scheduled_at.clone().unwrap_or_default()
        };

        let bo_text = if self.match_type == "best_of"{
            format!("BO{}", self.number_of_games).to_string()
        } else {
            self.match_type.to_string()
        };

        let league = self.league.name.trim().to_string();
        let serie = if self.serie.name.as_deref().unwrap_or("").trim().is_empty() {
            self.serie.full_name.clone()
        } else {
            self.serie.name.clone().unwrap_or_default()
        };

        MatchUI { 
            title: self.name.clone(),
            time_text,
            score_text: format!("{}:{}", s0, s1).into(),
            bo_text,
            status: self.status.clone(),
            league: format!("{}/{}/{}",league,serie,self.tournament.name).into(),
            team_a,
            team_a_logo: o0.and_then(|o| o.image_url.clone()).unwrap_or_default(),
            team_b,
            team_b_logo: o1.and_then(|o| o.image_url.clone()).unwrap_or_default(),
            stream_url,
        }
        

    }
}

pub async fn clients(game: &str) -> Result<Vec<MatchUI>, Apperror> {
    let path = format!("src/json/{}.json", game);
    let fs = fs::read_to_string(path)
        .await
        .map_err(|e| Apperror::write(&game, e))?;

    let matche: GameCache = serde_json::from_str(&fs).map_err(|e| Apperror::json(&game, e))?;

    let cache: Vec<MatchUI> =matche.matches.iter().map(|m| m.formats()).collect();

    Ok(cache)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{GameCache,matchs::MatchUI};
    #[test]
    fn test_formats_dota2() {
        let path = "src/json/dota2.json";
        let fs = std::fs::read_to_string(path).expect("read json failed");
        let cache: GameCache =serde_json::from_str(&fs).expect("parse json failed");

        let matches_serde: Vec<MatchUI> = cache.matches.iter().map(|m| m.formats()).collect();

        println!("total matches: {}", matches_serde.len());
        for m in &matches_serde {
            println!("*********************");
            println!("title: {}", m.title);
            println!("time: {}", m.time_text);
            println!("score: {}", m.score_text);
            println!("bo: {}", m.bo_text);
            println!("status: {}", m.status);
            println!("league: {}", m.league);
            println!("team_a: {} ({})", m.team_a, m.team_a_logo);
            println!("team_b: {} ({})", m.team_b, m.team_b_logo);
            println!("stream: {}", m.stream_url)

        }

        assert!(!matches_serde.is_empty());
    }
}