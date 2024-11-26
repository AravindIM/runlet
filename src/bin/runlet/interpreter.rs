use std::fmt::Debug;

use runlet::{Machine, MachineException};
use rustyline::{error::ReadlineError, DefaultEditor};

use crate::assembler::{Assembler, AssemblerError};

pub enum InterpreterError {
    Crash,
    KeyboardInterrupt,
    Exit,
    AssemblerError(AssemblerError),
    MachineException(MachineException),
}

impl Debug for InterpreterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Crash => write!(f, "ERROR: Interpreter Crashed"),
            Self::MachineException(e) => write!(f, "ERROR: {:?}", e),
            Self::AssemblerError(e) => write!(f, "ERROR: {:?}", e),
            Self::KeyboardInterrupt => write!(f, "ERROR: Keyboard Interrupt"),
            Self::Exit => write!(f, "Bye"),
        }
    }
}

impl From<AssemblerError> for InterpreterError {
    fn from(value: AssemblerError) -> Self {
        Self::AssemblerError(value)
    }
}

impl From<MachineException> for InterpreterError {
    fn from(value: MachineException) -> Self {
        Self::MachineException(value)
    }
}

impl From<ReadlineError> for InterpreterError {
    fn from(value: ReadlineError) -> Self {
        match value {
            ReadlineError::Interrupted => Self::KeyboardInterrupt,
            ReadlineError::Eof => Self::Exit,
            _ => Self::Crash,
        }
    }
}

fn interpret_line(
    rl: &mut DefaultEditor,
    machine: &mut Machine,
    is_prev_success: bool,
) -> Result<(), InterpreterError> {
    let prev_stat: String;
    let text_end = machine.text_segment_end();
    if is_prev_success == false {
        prev_stat = " \u{2717} ".to_string();
    } else if text_end > 0 {
        prev_stat = " \u{2713} ".to_string();
    } else {
        prev_stat = " ".to_string();
    }
    let line = rl.readline(&format!("[{}]{}>> ", text_end, prev_stat))?;
    let input = line;
    let assembler = Assembler::new();
    match assembler.assemble(&input)? {
        Some(instruction) => {
            rl.add_history_entry(input)?;
            let result = machine.execute_instruction(&instruction)?;
            match result {
                Some(output) => println!("{}", output),
                None => {}
            }
            Ok(())
        }
        None => Ok(()),
    }
}

pub fn run_interpreter() -> Result<(), InterpreterError> {
    let mut machine = Machine::new();
    let mut rl = DefaultEditor::new()?;
    let mut is_prev_success = true;
    println!("Welcome to Runlet!");
    loop {
        let result = interpret_line(&mut rl, &mut machine, is_prev_success);
        match result {
            Err(e) => match e {
                InterpreterError::AssemblerError(_) => {
                    eprintln!("{:?}", e);
                    is_prev_success = false;
                }
                _ => {
                    return Err(e);
                }
            },
            Ok(_) => {
                is_prev_success = true;
            }
        }
    }
}
