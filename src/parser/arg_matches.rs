use std::{any::Any, collections::HashMap};

use crate::{
    error::{Error, ErrorKind},
    parser::AnyValue,
};

pub struct ArgMatches {
    pub(crate) values: HashMap<String, Vec<AnyValue>>,
}

impl ArgMatches {
    pub fn try_get_one<'a, T: Any>(&'a self, name: &str) -> Result<Option<&'a T>, Error> {
        match self.values.get(name).and_then(|x| x.first()) {
            Some(value) => value
                .downcast_ref::<T>()
                .ok_or_else(|| {
                    Error::new(ErrorKind::UnableToDowncast(format!(
                        "Unable to downcast: {}",
                        name
                    )))
                })
                .map(|x| Some(x)),
            None => Ok(None),
        }
    }

    pub fn get_many<'a, T: Any>(&'a self, name: &str) -> Vec<Result<Option<&'a T>, Error>> {
        match self.values.get(name) {
            None => {
                let mut empty_vec = Vec::new();
                empty_vec.push(Ok(None));
                return empty_vec;
            }
            Some(value_vec) => {
                let mut parsed_vec = Vec::new();
                for value in value_vec {
                    let parsed = value.downcast_ref::<T>().map(Some).ok_or_else(|| {
                        Error::new(ErrorKind::UnableToDowncast(format!(
                            "Unable to downcast: {}",
                            name
                        )))
                    });
                    parsed_vec.push(parsed);
                }
                parsed_vec
            }
        }
    }
}
