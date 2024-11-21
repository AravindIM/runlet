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
}

pub enum MachineError {
    StackUnderflow,
}
