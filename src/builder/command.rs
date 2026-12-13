use crate::Arg;

pub struct Command {
    name: String,
    pub(crate) args: Vec<Arg>,
}

impl Command {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            args: Vec::new(),
        }
    }

    pub fn arg(mut self, arg: Arg) -> Self {
        self.args.push(arg);
        self
    }

    pub(crate) fn find_arg(&self, long: &str) -> Option<&Arg> {
        self.args.iter().find(|x| x.long == long)
    }

    pub fn get_name(&self) -> String {
        self.name.clone()
    }

    pub fn debug_get_arg_count(&self) -> usize {
        self.args.len()
    }
}
