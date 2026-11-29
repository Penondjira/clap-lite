use crate::ArgAction;
use crate::builder::value_parser::ValueParser;
use crate::error::Error;
use crate::error::ErrorKind;
use crate::parser::AnyValue;
use std::any::Any;
use std::collections::HashMap;

pub struct Arg {
    pub(crate) name: String,
    pub(crate) long: String,
    pub(crate) required: bool,
    pub(crate) action: ArgAction,
    pub(crate) default_value: Option<AnyValue>,
    value_parser: Option<Box<dyn ValueParser>>,
}

impl Arg {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            long: name.to_string(),
            required: false,
            action: ArgAction::Set,
            default_value: None,
            value_parser: None,
        }
    }

    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    pub fn long(mut self, long: &str) -> Self {
        self.long = long.to_string();
        self
    }

    pub fn action(mut self, action: ArgAction) -> Self {
        self.action = action;
        self
    }

    pub(crate) fn do_action(
        &self,
        arg_map: &mut HashMap<String, Vec<AnyValue>>,
        args_iter: &mut dyn Iterator<Item = String>,
    ) -> Result<(), Error> {
        match self.action {
            ArgAction::Set => {
                let parsed = get_parsed(self, args_iter)?;

                if arg_map.insert(self.name.clone(), vec![parsed]).is_some() {
                    return Err(Error::new(ErrorKind::FlagSetTwice(format!(
                        "Flag set twice: {}",
                        self.name
                    ))));
                }

                return Ok(());
            }

            ArgAction::Append => {
                let parsed = get_parsed(self, args_iter)?;
                arg_map.entry(self.name.clone()).or_default().push(parsed);

                return Ok(());
            }

            ArgAction::SetTrue => {
                if arg_map
                    .insert(self.name.clone(), vec![AnyValue::new(true)])
                    .is_some()
                {
                    return Err(Error::new(ErrorKind::FlagSetTwice(format!(
                        "Flag set twice: {}",
                        self.name
                    ))));
                }

                return Ok(());
            }
            ArgAction::Count => {
                if arg_map.contains_key(&self.name) {
                    let count = arg_map
                        .get(&self.name)
                        .unwrap()
                        .first()
                        .unwrap()
                        .downcast_ref::<u8>()
                        .unwrap();
                    let new_count = count.saturating_add(1);
                    arg_map.insert(self.name.clone(), vec![AnyValue::new(new_count)]);
                } else {
                    arg_map.insert(self.name.clone(), vec![AnyValue::new(1 as u8)]);
                }
                return Ok(());
            }
        }
    }

    pub fn default_value<T: Any + Send + Sync>(mut self, value: T) -> Self {
        self.default_value = Some(AnyValue::new(value));
        self
    }

    pub fn value_parser(mut self, parser: Box<dyn ValueParser>) -> Self {
        self.value_parser = Some(parser);
        self
    }

    fn parse_value(&self, value: &str) -> Result<AnyValue, Error> {
        match self.value_parser.as_ref() {
            Some(p) => p.parse(value),
            None => Ok(AnyValue::new(value.to_string())),
        }
    }
}

fn get_parsed(arg: &Arg, args_iter: &mut dyn Iterator<Item = String>) -> Result<AnyValue, Error> {
    let value = args_iter
        .next()
        .ok_or(Error::new(ErrorKind::FlagDeclaredWithoutValue(format!(
            "Flag: {} found. But no value found after.",
            arg.name
        ))))?;
    if value.starts_with("--") {
        return Err(Error::new(ErrorKind::FlagDeclaredWithoutValue(format!(
            "Flag: {} found. But no value found after.",
            arg.name
        ))));
    }

    arg.parse_value(&value)
}
