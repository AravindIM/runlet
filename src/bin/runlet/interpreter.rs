use std::fmt::Debug;

use runlet::{Machine, MachineException};
use rustyline::{error::ReadlineError, DefaultEditor};

use crate::assembler::Assembler;

pub enum InterpreterError {
    Crash,
    KeyboardInterrupt,
    Exit,
    MachineException(MachineException),
}

impl Debug for InterpreterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Crash => write!(f, "ERROR: Interpreter Crashed"),
            Self::MachineException(e) => write!(f, "ERROR: {:?}", e),
            Self::KeyboardInterrupt => write!(f, "ERROR: Keyboard Interrupt"),
            Self::Exit => write!(f, "Bye"),
        }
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

enum LineState {
    Instruction,
    Empty,
}

fn interpret_line(
    rl: &mut DefaultEditor,
    machine: &mut Machine,
    pc: usize,
    is_prev_success: bool,
) -> Result<LineState, InterpreterError> {
    let prev_stat: String;
    if is_prev_success == false {
        prev_stat = " \u{2717} ".to_string();
    } else if pc > 0 {
        prev_stat = " \u{2713} ".to_string();
    } else {
        prev_stat = " ".to_string();
    }
    let line = rl.readline(&format!("[{}]{}>> ", pc, prev_stat))?;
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
            Ok(LineState::Instruction)
        }
        None => Ok(LineState::Empty),
    }
}

pub fn run_interpreter() -> Result<(), InterpreterError> {
    let mut machine = Machine::new();
    let mut rl = DefaultEditor::new()?;
    let mut is_prev_success = true;
    println!("Welcome to Runlet!");
    let mut pc: usize = 0;
    loop {
        let result = interpret_line(&mut rl, &mut machine, pc, is_prev_success);
        match result {
            Err(e) => match e {
                InterpreterError::MachineException(_) => {
                    eprintln!("{:?}", e);
                    is_prev_success = false;
                }
                _ => {
                    return Err(e);
                }
            },
            Ok(LineState::Instruction) => {
                pc += 1;
                is_prev_success = true;
            }
            Ok(LineState::Empty) => {}
        }
    }
}
