use serde::Serialize;
use std::io;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{0}")]
    ChromeNotFound(String),
    #[error("{0}")]
    ChromeSpawnFailed(String),
    #[error("{0}")]
    ProfileNotFound(String),
    #[error("{0}")]
    ProfileNameInvalid(String),
    #[error("{0}")]
    DuplicateName(String),
    #[error("{0}")]
    InvalidColor(String),
    #[error("{0}")]
    InvalidProxy(String),
    #[error("{0}")]
    InvalidUserAgent(String),
    #[error("{0}")]
    StoreCorrupt(String),
    #[error("{0}")]
    Io(String),
}

impl AppError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::ChromeNotFound(_) => "CHROME_NOT_FOUND",
            Self::ChromeSpawnFailed(_) => "CHROME_SPAWN_FAILED",
            Self::ProfileNotFound(_) => "PROFILE_NOT_FOUND",
            Self::ProfileNameInvalid(_) => "PROFILE_NAME_INVALID",
            Self::DuplicateName(_) => "DUPLICATE_NAME",
            Self::InvalidColor(_) => "INVALID_COLOR",
            Self::InvalidProxy(_) => "INVALID_PROXY",
            Self::InvalidUserAgent(_) => "INVALID_USER_AGENT",
            Self::StoreCorrupt(_) => "STORE_CORRUPT",
            Self::Io(_) => "IO",
        }
    }
}

impl From<io::Error> for AppError {
    fn from(value: io::Error) -> Self {
        Self::Io(value.to_string())
    }
}

impl From<serde_json::Error> for AppError {
    fn from(value: serde_json::Error) -> Self {
        Self::Io(value.to_string())
    }
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        #[derive(Serialize)]
        struct Payload<'a> {
            code: &'a str,
            message: String,
        }

        Payload {
            code: self.code(),
            message: self.to_string(),
        }
        .serialize(serializer)
    }
}
