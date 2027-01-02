use slint::ModelRc;
use slint::VecModel;
use crate::clients::clients;

slint::include_modules!();

pub async fn ui(game: &str) {
    let matches = match clients(game).await {
        Ok(list) => list,
        Err(e) => {
            eprintln!("can't load match: {:?}", e);
            return;
        }
    };
    let matches: Vec<Matchs> = matches
        .into_iter()
        .map(|m| Matchs {
            id: 0,
            titles: m.title.into(),
            league: m.league.into(),
            serie: String::new().into(),
            tournament: String::new().into(),
            bo_text: m.bo_text.into(),
            time_text: m.time_text.into(),
            score_text: m.score_text.into(),
            team_a: m.team_a.into(),
            team_a_logo: m.team_a_logo.into(),
            team_b: m.team_b.into(),
            team_b_logo: m.team_b_logo.into(),
            stream_url: m.stream_url.into(),
            status: m.status.into(),
        })
        .collect();
    let window = MainWindow::new().unwrap();

    window.set_matches(ModelRc::new(VecModel::from(matches)));

    window.run().unwrap();
}
