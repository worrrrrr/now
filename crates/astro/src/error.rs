use thiserror::Error;

#[derive(Debug, Error)]
pub enum AstroError {
    #[error("unknown timezone '{input}'; nearest matches: {}", .suggestions.join(", "))]
    UnknownTimezone {
        input: String,
        suggestions: Vec<String>,
    },
    #[error("local time is ambiguous or does not exist in {0}")]
    AmbiguousTime(String),
    #[error("invalid coordinates: {0}")]
    InvalidCoordinates(String),
    #[error("ephemeris error: {0}")]
    Ephemeris(String),
    #[error("unsupported track: {0}")]
    UnsupportedTrack(String),
}

impl AstroError {
    pub const fn code(&self) -> &'static str {
        match self {
            Self::UnknownTimezone { .. } => "unknown_timezone",
            Self::AmbiguousTime(_) => "ambiguous_time",
            Self::InvalidCoordinates(_) => "invalid_coordinates",
            Self::Ephemeris(_) => "ephemeris_error",
            Self::UnsupportedTrack(_) => "unsupported_track",
        }
    }
}
