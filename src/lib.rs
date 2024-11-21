#[derive(Debug)]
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

    pub fn pop(&mut self) -> Result<String, MachineError> {
        let element = self.stack.pop();
        match element {
            Some(word) => Ok(word),
            None => Err(MachineError::StackUnderflow),
        }
    }
}

pub enum MachineError {
    StackUnderflow,
}
