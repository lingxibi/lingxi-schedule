use tokio::fs;

pub fn ui_read(game: &game) -> std::io::Result<String>{

    let path = format!("src/json/{}.json");

    let read = fs::read_to_string();
}