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
            InterpreterError::MachineException(e) => write!(f, "{:?}", e),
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

fn parse_string(raw_string: &str) -> Result<String, InterpreterError> {
    enum ParseState {
        BeforeQuote,
        InsideQuote,
        AfterQuote,
    }
    let mut result = String::new();
    let mut chars = raw_string.chars().peekable();
    let mut parse_state = ParseState::BeforeQuote;
    while let Some(c) = chars.next() {
        match parse_state {
            ParseState::BeforeQuote => {
                if c == '"' {
                    parse_state = ParseState::InsideQuote;
                } else {
                    return Err(MachineException::MalformedOperand.into());
                }
            }
            ParseState::InsideQuote => {
                if c == '\\' {
                    match chars.next() {
                        Some('n') => {
                            result.push('\n');
                        }
                        Some('r') => {
                            result.push('\r');
                        }
                        Some('t') => {
                            result.push('\t');
                        }
                        Some('\\') => {
                            result.push('\\');
                        }
                        Some('"') => {
                            result.push('"');
                        }
                        Some('0') => {
                            result.push('\0');
                        }
                        _ => return Err(MachineException::MalformedOperand.into()),
                    }
                } else if c == '"' {
                    parse_state = ParseState::AfterQuote;
                } else {
                    result.push(c);
                }
            }
            ParseState::AfterQuote => {
                return Err(MachineException::MalformedOperand.into());
            }
        }
    }
    match parse_state {
        ParseState::AfterQuote => Ok(result),
        _ => Err(MachineException::MalformedOperand.into()),
    }
}

fn interpret_line(rl: &mut DefaultEditor, machine: &mut Machine) -> Result<(), InterpreterError> {
    let line = rl.readline(">> ")?;
    let input = line.as_str();
    rl.add_history_entry(input)?;
    let instruction: Vec<String> = input.splitn(2, ' ').map(|word| word.to_string()).collect();
    if instruction.len() != 2 {
        return Err(MachineException::MalformedInstruction.into());
    } else {
        let operation = instruction.get(0).unwrap().to_lowercase();
        let operand = instruction.get(1).unwrap().to_string();
        if operation == "push" {
            let formatted_string = parse_string(&operand)?;
            machine.push(formatted_string);
            dbg!(&machine);
        } else {
            return Err(MachineException::UnknownInstruction.into());
        }
    }
    return Ok(());
}

fn run_interpreter() -> Result<(), InterpreterError> {
    let mut machine = Machine::new();
    let mut rl = DefaultEditor::new()?;
    println!("Welcome to Runlet!");
    loop {
        let result = interpret_line(&mut rl, &mut machine);
        match result {
            Err(InterpreterError::MachineException(e)) => {
                eprintln!("{:?}", e);
            }
            Err(e) => {
                return Err(e);
            }
            _ => {}
        }
    }
}

fn main() {
    if let Err(e) = run_interpreter() {
        eprintln!("{:?}", e);
    }
}
