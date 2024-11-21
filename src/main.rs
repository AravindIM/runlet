use std::fmt::{Debug, Display};

use runlet::{Machine, MachineException};
use rustyline::{error::ReadlineError, DefaultEditor};

enum InterpreterError {
    Crash,
    KeyboardInterrupt,
    Exit,
    MachineException(MachineException),
}

impl Display for InterpreterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InterpreterError::Crash => write!(f, "Interpreter Crashed"),
            InterpreterError::MachineException(e) => write!(f, "{}", e),
            InterpreterError::KeyboardInterrupt => write!(f, "Keyboard Interrupt"),
            InterpreterError::Exit => write!(f, "Bye"),
        }
    }
}

impl From<MachineException> for InterpreterError {
    fn from(value: MachineException) -> Self {
        InterpreterError::MachineException(value)
    }
}

impl From<ReadlineError> for InterpreterError {
    fn from(value: ReadlineError) -> Self {
        match value {
            ReadlineError::Interrupted => InterpreterError::KeyboardInterrupt,
            ReadlineError::Eof => InterpreterError::Exit,
            _ => InterpreterError::Crash,
        }
    }
}

impl Debug for InterpreterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InterpreterError::Exit => write!(f, "{}!", self),
            _ => write!(f, "ERROR: {}!", self),
        }
    }
}

fn run_interpreter() -> Result<(), InterpreterError> {
    let mut machine = Machine::new();
    let mut rl = DefaultEditor::new()?;
    println!("Welcome to Runlet!");
    loop {
        let line = rl.readline(">> ")?;
        let input = line.as_str();
        rl.add_history_entry(input)?;
        let instruction: Vec<String> = input
            .split_whitespace()
            .map(|word| word.to_string())
            .collect();
        if instruction.len() != 2 {
            return Err(MachineException::MalformedInstruction.into());
        } else {
            let operation = instruction.get(0).unwrap().to_lowercase();
            let operand = instruction.get(1).unwrap().to_string();
            if operation == "push" {
                machine.push(operand);
                dbg!(&machine);
            } else {
                return Err(MachineException::UnknownInstruction.into());
            }
        }
        return Ok(());
    }
}

fn main() {
    if let Err(e) = run_interpreter() {
        eprintln!("{:?}", e);
    }
}
