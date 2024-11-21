pub struct Machine {
    stack: Vec<String>,
}

impl Machine {
    pub fn new() -> Machine {
        Machine { stack: vec![] }
    }
}
