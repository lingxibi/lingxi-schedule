use serde::{Deserialize, Serialize};

pub type MatchList = Vec<Match>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameCache {
    pub matches: Vec<Match>,
}
#[derive(Debug, Clone)]
pub struct  MatchUI {
    pub title: String,
    pub time_text: String,
    pub score_text: String,
    pub bo_text: String,
    pub status: String,
    pub league: String,
    pub team_a: String,
    pub team_a_logo: String,
    pub team_b: String,
    pub team_b_logo: String,
    pub stream_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Match {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub status: String,
    pub match_type: String,
    pub number_of_games: u32,
    pub scheduled_at: Option<String>,
    pub begin_at: Option<String>,
    pub end_at: Option<String>,
    pub original_scheduled_at: Option<String>,
    pub modified_at: Option<String>,
    pub forfeit: bool,
    pub draw: bool,
    pub rescheduled: bool,
    pub detailed_stats: bool,
    pub tournament_id: u64,
    pub serie_id: u64,
    pub league_id: u64,
    pub winner_id: Option<u64>,
    pub winner_type: Option<String>,
    pub game_advantage: Option<u64>,
    pub videogame: Videogame,
    pub tournament: Tournament,
    pub serie: Serie,
    pub league: League,
    pub opponents: Vec<OpponentWrapper>,
    pub results: Vec<MatchResult>,
    pub games: Vec<Game>,
    pub streams_list: Vec<Stream>,
    pub live: Live,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Videogame {
    pub id: u64,
    pub name: String,
    pub slug: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tournament {
    pub id: u64,
    pub name: String,
    #[serde(rename = "type")]
    pub tournament_type: Option<String>,
    pub country: Option<String>,
    pub slug: String,
    pub begin_at: Option<String>,
    pub end_at: Option<String>,
    pub detailed_stats: bool,
    pub winner_id: Option<u64>,
    pub winner_type: Option<String>,
    pub region: Option<String>,
    pub serie_id: u64,
    pub modified_at: Option<String>,
    pub league_id: u64,
    pub prizepool: Option<String>,
    pub tier: Option<String>,
    pub has_bracket: bool,
    pub live_supported: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Serie {
    pub id: u64,
    pub name: Option<String>,
    pub year: Option<u32>,
    pub slug: String,
    pub begin_at: Option<String>,
    pub end_at: Option<String>,
    pub winner_id: Option<u64>,
    pub winner_type: Option<String>,
    pub modified_at: Option<String>,
    pub league_id: u64,
    pub season: Option<String>,
    pub full_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct League {
    pub id: u64,
    pub name: String,
    pub url: Option<String>,
    pub slug: String,
    pub modified_at: Option<String>,
    pub image_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpponentWrapper {
    #[serde(rename = "type")]
    pub opponent_type: String,
    pub opponent: Team,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Team {
    pub id: u64,
    pub name: String,
    pub location: Option<String>,
    pub slug: String,
    pub modified_at: Option<String>,
    pub acronym: Option<String>,
    pub image_url: Option<String>,
    pub dark_mode_image_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchResult {
    pub score: i32,
    pub team_id: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Game {
    pub id: u64,
    pub position: u32,
    pub status: String,
    pub complete: bool,
    pub finished: bool,
    pub forfeit: bool,
    pub detailed_stats: bool,
    pub match_id: u64,
    pub length: Option<u64>,
    pub begin_at: Option<String>,
    pub end_at: Option<String>,
    pub winner: GameWinner,
    pub winner_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameWinner {
    pub id: Option<u64>,
    #[serde(rename = "type")]
    pub winner_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stream {
    pub main: bool,
    pub official: bool,
    pub language: Option<String>,
    pub embed_url: Option<String>,
    pub raw_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Live {
    pub supported: bool,
    pub url: Option<String>,
    pub opens_at: Option<String>,
}
