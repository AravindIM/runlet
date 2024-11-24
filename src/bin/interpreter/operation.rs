use std::fmt::Display;

use runlet::{Machine, MachineException};

type OpFunc = fn(&mut Machine, Option<String>) -> Result<Option<String>, MachineException>;

pub struct Operation {
    pub name: String,
    pub func: OpFunc,
}

impl Operation {
    pub fn new(name: String, func: OpFunc) -> Self {
        Self { name, func }
    }
}

impl Display for Operation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)
    }
}
