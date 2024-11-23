use core::fmt;
use std::fmt::Debug;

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
        f.debug_list().entries(self.stack.iter().rev()).finish()
    }
}

pub enum MachineException {
    StackUnderflow,
    MalformedInstruction,
    MalformedOperand,
    UnknownInstruction,
    Arithmetic,
}

impl Debug for MachineException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StackUnderflow => write!(f, "Stack Underflow Exception"),
            Self::MalformedInstruction => write!(f, "Malformed Instruction Exception"),
            Self::MalformedOperand => write!(f, "Malformed Operand Exception"),
            Self::UnknownInstruction => write!(f, "Unknown Instruction Exception"),
            Self::Arithmetic => write!(f, "Arithmetic Exception"),
        }
    }
}
