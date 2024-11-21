use core::fmt;
use std::fmt::Display;

pub struct Machine {
    stack: Vec<String>,
}

impl Machine {
    pub fn new() -> Machine {
        Machine { stack: vec![] }
    }

    pub fn push(&mut self, word: String) {
        self.stack.push(word);
    }

    pub fn pop(&mut self) -> Result<String, MachineException> {
        let element = self.stack.pop();
        match element {
            Some(word) => Ok(word),
            None => Err(MachineException::StackUnderflow),
        }
    }
}

impl fmt::Debug for Machine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.stack.iter()).finish()
    }
}

pub enum MachineException {
    StackUnderflow,
    MalformedInstruction,
    MalformedOperand,
    UnknownInstruction,
}

impl Display for MachineException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MachineException::StackUnderflow => write!(f, "Stack Overflow Exception"),
            MachineException::MalformedInstruction => write!(f, "Malformed Instruction Exception"),
            MachineException::MalformedOperand => write!(f, "Malformed Operand Exception"),
            MachineException::UnknownInstruction => write!(f, "Unknown Instruction Exception"),
        }
    }
}
