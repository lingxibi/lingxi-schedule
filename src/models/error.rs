use thiserror::Error;

#[derive(Error, Debug)]
pub enum Apperror {
    #[error("fetch error!!! [{game}]: {source}")]
    ClientFalied {
        game: String,
        #[source]
        source: reqwest::Error,
    },

    #[error("API error!!! [{game}]: {status}")]
    ApiStatusError {
        game: String,
        status: reqwest::StatusCode,
    },

    #[error("Json error!!! [{game}]: {source}")]
    JsonError {
        game: String,
        #[source]
        source: serde_json::Error,
    },

    #[error("file can't write!!! [{game}]: {source}")]
    FileWriteError {
        game: String,
        #[source]
        source: std::io::Error,
    },

    #[error("can't get time: {0}")]
    TimeError(#[from] std::time::SystemTimeError),

    #[error("work error: {0}")]
    TaskJoinError(#[from] tokio::task::JoinError),
}

impl Apperror {
    pub fn client(game: &str, source: reqwest::Error) -> Self {
        Self::ClientFalied {
            game: game.to_owned(),
            source,
        }
    }
    pub fn status(game: &str, status: reqwest::StatusCode) -> Self {
        Self::ApiStatusError {
            game: game.to_owned(),
            status,
        }
    }
    pub fn json(game: &str, source: serde_json::Error) -> Self {
        Self::JsonError {
            game: game.to_owned(),
            source,
        }
    }
    pub fn write(game: &str, source: std::io::Error) -> Self {
        Self::FileWriteError {
            game: game.to_owned(),
            source,
        }
    }
}
