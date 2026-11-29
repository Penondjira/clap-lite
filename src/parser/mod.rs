mod any_value;
mod arg_matches;

use crate::Command;
use crate::error::Error;
use crate::error::ErrorKind;
use std::collections::HashMap;

pub use self::any_value::AnyValue;
pub use self::arg_matches::ArgMatches;

pub fn parse_args(command: &Command, args: Vec<String>) -> Result<ArgMatches, Error> {
    let mut arg_map: HashMap<String, Vec<AnyValue>> = HashMap::new();

    let mut args_iter = args.into_iter();
    while let Some(word) = args_iter.next() {
        if word.starts_with("--") {
            let flag_suffix = &word[2..];
            match command.find_arg(&flag_suffix) {
                Some(arg) => arg.do_action(&mut arg_map, &mut args_iter)?,
                None => {
                    return Err(Error::new(ErrorKind::UndeclaredFlag(format!(
                        "Flag found: {}. But this flag was not declared in the command",
                        flag_suffix
                    ))));
                }
            }
        } else {
            return Err(Error::new(ErrorKind::ValueFoundWithoutPrecedingFlag(
                format!(
                    "Found word: {}. But needs a flag preceding it so know what this value is for",
                    word
                ),
            )));
        }
    }

    for command_arg in &command.args {
        if !arg_map.contains_key(&command_arg.name) {
            match command_arg.default_value.as_ref() {
                Some(inner_default) => {
                    arg_map.insert(command_arg.name.clone(), vec![inner_default.clone()]);
                }
                None => match command_arg.action.implicit_default() {
                    Some(inner_default) => {
                        arg_map.insert(command_arg.name.clone(), vec![inner_default]);
                    }
                    None => {
                        if command_arg.required {
                            return Err(Error::new(ErrorKind::RequiredFlagNotSet(format!(
                                "Argument set as required: {}. But flag not set.",
                                command_arg.name
                            ))));
                        }
                    }
                },
            }
        }
    }

    Ok(ArgMatches { values: arg_map })
}
