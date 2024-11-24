use std::{
    collections::HashMap,
    fmt::{Debug, Display},
    ops::Rem,
    str::FromStr,
};

use num_traits::Num;
use runlet::{Machine, MachineException};
use rustyline::{error::ReadlineError, DefaultEditor};

type OpFunc = fn(&mut Machine, Option<String>) -> Result<Option<String>, MachineException>;

struct Operation {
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

struct InstructionTable(HashMap<String, Operation>);

impl InstructionTable {
    fn push(
        machine: &mut Machine,
        operand: Option<String>,
    ) -> Result<Option<String>, MachineException> {
        match operand {
            Some(operand) => {
                if operand.parse::<f64>().is_ok() {
                    machine.push(operand);
                } else {
                    let formatted_string = parse_string(&operand)?;
                    machine.push(formatted_string);
                }
                Ok(None)
            }
            None => Err(MachineException::MalformedInstruction),
        }
    }

    fn pop(
        machine: &mut Machine,
        operand: Option<String>,
    ) -> Result<Option<String>, MachineException> {
        match operand {
            Some(_) => Err(MachineException::MalformedInstruction),
            None => Ok(Some(machine.pop()?)),
        }
    }

    fn add<T: Num + Debug + FromStr>(
        machine: &mut Machine,
        operand: Option<String>,
    ) -> Result<Option<String>, MachineException> {
        match operand {
            Some(_) => Err(MachineException::MalformedInstruction),
            None => {
                let op1 = machine.pop()?.parse::<T>();
                let op2 = machine.pop()?.parse::<T>();
                if let (Ok(op1), Ok(op2)) = (op1, op2) {
                    let result = op1 + op2;
                    machine.push(format!("{:?}", result));
                    Ok(None)
                } else {
                    Err(MachineException::MalformedOperand)
                }
            }
        }
    }

    fn sub<T: Num + Debug + FromStr>(
        machine: &mut Machine,
        operand: Option<String>,
    ) -> Result<Option<String>, MachineException> {
        match operand {
            Some(_) => Err(MachineException::MalformedInstruction),
            None => {
                let op1 = machine.pop()?.parse::<T>();
                let op2 = machine.pop()?.parse::<T>();
                if let (Ok(op1), Ok(op2)) = (op1, op2) {
                    let result = op1 - op2;
                    machine.push(format!("{:?}", result));
                    Ok(None)
                } else {
                    Err(MachineException::MalformedOperand)
                }
            }
        }
    }

    fn mul<T: Num + Debug + FromStr>(
        machine: &mut Machine,
        operand: Option<String>,
    ) -> Result<Option<String>, MachineException> {
        match operand {
            Some(_) => Err(MachineException::MalformedInstruction),
            None => {
                let op1 = machine.pop()?.parse::<T>();
                let op2 = machine.pop()?.parse::<T>();
                if let (Ok(op1), Ok(op2)) = (op1, op2) {
                    let result = op1 * op2;
                    machine.push(format!("{:?}", result));
                    Ok(None)
                } else {
                    Err(MachineException::MalformedOperand)
                }
            }
        }
    }

    fn div<T: Num + Debug + FromStr>(
        machine: &mut Machine,
        operand: Option<String>,
    ) -> Result<Option<String>, MachineException> {
        match operand {
            Some(_) => Err(MachineException::MalformedInstruction),
            None => {
                let op1 = machine.pop()?.parse::<T>();
                let op2 = machine.pop()?.parse::<T>();
                let zero = "0".parse::<T>();
                if let (Ok(op1), Ok(op2), Ok(zero)) = (op1, op2, zero) {
                    if op2 != zero {
                        let result = op1 / op2;
                        machine.push(format!("{:?}", result));
                        Ok(None)
                    } else {
                        Err(MachineException::Arithmetic)
                    }
                } else {
                    Err(MachineException::MalformedOperand)
                }
            }
        }
    }

    fn rem<T: Num + Rem + Debug + FromStr>(
        machine: &mut Machine,
        operand: Option<String>,
    ) -> Result<Option<String>, MachineException> {
        match operand {
            Some(_) => Err(MachineException::MalformedInstruction),
            None => {
                let op1 = machine.pop()?.parse::<T>();
                let op2 = machine.pop()?.parse::<T>();
                if let (Ok(op1), Ok(op2)) = (op1, op2) {
                    let result = op1 % op2;
                    machine.push(format!("{:?}", result));
                    Ok(None)
                } else {
                    Err(MachineException::MalformedOperand)
                }
            }
        }
    }

    fn ncmp<T: Num + PartialOrd + Debug + FromStr>(
        machine: &mut Machine,
        operand: Option<String>,
    ) -> Result<Option<String>, MachineException> {
        match operand {
            Some(_) => Err(MachineException::MalformedInstruction),
            None => {
                let op1 = machine.pop()?.parse::<T>();
                let op2 = machine.pop()?.parse::<T>();
                if let (Ok(op1), Ok(op2)) = (op1, op2) {
                    if op1 == op2 {
                        machine.push(format!("{}", 0));
                    } else if op1 > op2 {
                        machine.push(format!("{}", 1));
                    } else {
                        machine.push(format!("{}", -1));
                    }
                    Ok(None)
                } else {
                    Err(MachineException::MalformedOperand)
                }
            }
        }
    }

    fn scmp(
        machine: &mut Machine,
        operand: Option<String>,
    ) -> Result<Option<String>, MachineException> {
        match operand {
            Some(_) => Err(MachineException::MalformedInstruction),
            None => {
                let op1 = machine.pop()?;
                let op2 = machine.pop()?;
                if op1 == op2 {
                    machine.push(format!("{}", 0));
                } else {
                    machine.push(format!("{}", 1));
                }
                Ok(None)
            }
        }
    }

    pub fn new() -> Self {
        let mut instruction_table = Self(HashMap::new());
        instruction_table.insert(Operation::new("push".to_string(), Self::push));
        instruction_table.insert(Operation::new("pop".to_string(), Self::pop));
        instruction_table.insert(Operation::new("iadd".to_string(), Self::add::<i64>));
        instruction_table.insert(Operation::new("isub".to_string(), Self::sub::<i64>));
        instruction_table.insert(Operation::new("imul".to_string(), Self::mul::<i64>));
        instruction_table.insert(Operation::new("idiv".to_string(), Self::div::<i64>));
        instruction_table.insert(Operation::new("imod".to_string(), Self::rem::<i64>));
        instruction_table.insert(Operation::new("icmp".to_string(), Self::ncmp::<i64>));
        instruction_table.insert(Operation::new("fadd".to_string(), Self::add::<f64>));
        instruction_table.insert(Operation::new("fsub".to_string(), Self::sub::<f64>));
        instruction_table.insert(Operation::new("fmul".to_string(), Self::mul::<f64>));
        instruction_table.insert(Operation::new("fdiv".to_string(), Self::div::<f64>));
        instruction_table.insert(Operation::new("fcmp".to_string(), Self::ncmp::<f64>));
        instruction_table.insert(Operation::new("scmp".to_string(), Self::scmp));
        return instruction_table;
    }

    fn insert(&mut self, op: Operation) {
        self.0.insert(op.to_string(), op);
    }

    fn find(&self, name: &str) -> Option<&Operation> {
        self.0.get(name)
    }
}

enum InterpreterError {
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

fn parse_string(raw_string: &str) -> Result<String, MachineException> {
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
                    return Err(MachineException::MalformedOperand);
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
                        _ => return Err(MachineException::MalformedOperand),
                    }
                } else if c == '"' {
                    parse_state = ParseState::AfterQuote;
                } else {
                    result.push(c);
                }
            }
            ParseState::AfterQuote => {
                return Err(MachineException::MalformedOperand);
            }
        }
    }
    match parse_state {
        ParseState::AfterQuote => Ok(result),
        _ => Err(MachineException::MalformedOperand.into()),
    }
}

enum LineState {
    Instruction,
    Empty,
}

fn interpret_line(
    rl: &mut DefaultEditor,
    machine: &mut Machine,
    mem_loc: usize,
    is_prev_success: bool,
) -> Result<LineState, InterpreterError> {
    let prev_stat: String;
    if is_prev_success == false {
        prev_stat = " \u{2717} ".to_string();
    } else if mem_loc > 0 {
        prev_stat = " \u{2713} ".to_string();
    } else {
        prev_stat = " ".to_string();
    }
    let line = rl.readline(&format!("[{}]{}>> ", mem_loc, prev_stat))?;
    let input = line.as_str().trim();
    let instruction_table = InstructionTable::new();
    if input.is_empty() == false {
        rl.add_history_entry(input)?;
        let instruction: Vec<String> = input.splitn(2, ' ').map(|word| word.to_string()).collect();
        if let Some(operation) = instruction.get(0) {
            match instruction_table.find(&operation) {
                Some(operation) => {
                    let operand = instruction.get(1);
                    match (operation.func)(machine, operand.cloned())? {
                        Some(output) => println!("{}", output),
                        None => {}
                    }
                }
                None => {
                    return Err(MachineException::UnknownInstruction.into());
                }
            }
        }
        Ok(LineState::Instruction)
    } else {
        Ok(LineState::Empty)
    }
}

fn run_interpreter() -> Result<(), InterpreterError> {
    let mut machine = Machine::new();
    let mut rl = DefaultEditor::new()?;
    let mut is_prev_success = true;
    println!("Welcome to Runlet!");
    let mut mem_loc: usize = 0;
    loop {
        let result = interpret_line(&mut rl, &mut machine, mem_loc, is_prev_success);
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
                mem_loc += 1;
                is_prev_success = true;
            }
            Ok(LineState::Empty) => {}
        }
    }
}

fn main() {
    if let Err(e) = run_interpreter() {
        eprintln!("{:?}", e);
    }
}
