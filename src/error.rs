use std::fmt::Display;

pub struct Error {
    kind: ErrorKind,
}

impl Error {
    pub fn new(kind: ErrorKind) -> Self {
        Self { kind }
    }

    pub fn get_details(&self) -> String {
        match &self.kind {
            ErrorKind::UndeclaredFlag(txt) => txt.clone(),
            ErrorKind::FlagDeclaredWithoutValue(txt) => txt.clone(),
            ErrorKind::ValueFoundWithoutPrecedingFlag(txt) => txt.clone(),
            ErrorKind::RequiredFlagNotSet(txt) => txt.clone(),
            ErrorKind::ValueParserFailedToParseValue(txt) => txt.clone(),
            ErrorKind::FlagSetTwice(txt) => txt.clone(),
            ErrorKind::UnableToDowncast(txt) => txt.clone(),
        }
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.get_details())
    }
}

#[non_exhaustive]
pub enum ErrorKind {
    UndeclaredFlag(String),
    FlagDeclaredWithoutValue(String),
    ValueFoundWithoutPrecedingFlag(String),
    RequiredFlagNotSet(String),
    ValueParserFailedToParseValue(String),
    FlagSetTwice(String),
    UnableToDowncast(String),
}
