use crate::error::Error;
use crate::error::ErrorKind;
use crate::parser::AnyValue;
use std::any::Any;

pub trait ValueParser {
    fn parse(&self, value: &str) -> Result<AnyValue, Error>;
}

impl<F, T, E> ValueParser for F
where
    F: Fn(&str) -> Result<T, E>,
    T: Any + Send + Sync,
    E: std::fmt::Display,
{
    fn parse(&self, value: &str) -> Result<AnyValue, Error> {
        self(value).map(|x| AnyValue::new(x)).map_err(|e| {
            Error::new(ErrorKind::ValueParserFailedToParseValue(format!(
                "{}",
                e.to_string()
            )))
        })
    }
}
