use std::{collections::HashMap, fmt::Debug, fs::read_to_string};

use regex::Regex;
use runlet::{Data, Jmp, MachineInstruction};

pub struct AssemblerOutput {
    pub text_segment_end: usize,
    pub instructions: Vec<MachineInstruction>,
    pub jmp_table: HashMap<String, usize>,
}

impl AssemblerOutput {
    pub fn new() -> Self {
        Self {
            text_segment_end: 0,
            instructions: vec![],
            jmp_table: HashMap::new(),
        }
    }
}

pub fn assemble_file(path: &str) -> Result<AssemblerOutput, AssemblerError> {
    let code = read_to_string(path).map_err(|_| AssemblerError::FileReadError(path.to_owned()))?;
    let text_segment_end: usize = 0;
    assemble_string(&code, text_segment_end)
}

fn assemble_string(code: &str, text_segment_end: usize) -> Result<AssemblerOutput, AssemblerError> {
    let mut assembler_output = AssemblerOutput::new();
    assembler_output.text_segment_end = text_segment_end;

    for line in code.lines() {
        let instruction: Vec<String> = line
            .trim()
            .splitn(2, ' ')
            .map(|word| word.to_string())
            .collect();

        if let Some(operation) = instruction.get(0) {
            let operand = instruction.get(1);
            if let Some(label) = parse_label(operation) {
                match operand {
                    Some(_) => return Err(AssemblerError::MalformedInstruction(line.to_string())),
                    None => {
                        assembler_output
                            .jmp_table
                            .insert(label, assembler_output.text_segment_end);
                    }
                }
            } else {
                match operation.as_str() {
                    "push" => match operand {
                        Some(operand) => {
                            assembler_output
                                .instructions
                                .push(MachineInstruction::Push(parse_word(operand)?));
                            assembler_output.text_segment_end += 1;
                        }
                        None => return Err(AssemblerError::MalformedInstruction(line.to_string())),
                    },
                    "pop" => match operand {
                        Some(_) => {
                            return Err(AssemblerError::MalformedInstruction(line.to_string()))
                        }
                        None => {
                            assembler_output.instructions.push(MachineInstruction::Pop);
                            assembler_output.text_segment_end += 1;
                        }
                    },
                    "iadd" => match operand {
                        Some(_) => {
                            return Err(AssemblerError::MalformedInstruction(line.to_string()))
                        }
                        None => {
                            assembler_output.instructions.push(MachineInstruction::IAdd);
                            assembler_output.text_segment_end += 1;
                        }
                    },
                    "isub" => match operand {
                        Some(_) => {
                            return Err(AssemblerError::MalformedInstruction(line.to_string()))
                        }
                        None => {
                            assembler_output.instructions.push(MachineInstruction::ISub);
                            assembler_output.text_segment_end += 1;
                        }
                    },
                    "imul" => match operand {
                        Some(_) => {
                            return Err(AssemblerError::MalformedInstruction(line.to_string()))
                        }
                        None => {
                            assembler_output.instructions.push(MachineInstruction::IMul);
                            assembler_output.text_segment_end += 1;
                        }
                    },
                    "idiv" => match operand {
                        Some(_) => {
                            return Err(AssemblerError::MalformedInstruction(line.to_string()))
                        }
                        None => {
                            assembler_output.instructions.push(MachineInstruction::IDiv);
                            assembler_output.text_segment_end += 1;
                        }
                    },
                    "imod" => match operand {
                        Some(_) => {
                            return Err(AssemblerError::MalformedInstruction(line.to_string()))
                        }
                        None => {
                            assembler_output.instructions.push(MachineInstruction::IMod);
                            assembler_output.text_segment_end += 1;
                        }
                    },
                    "icmp" => match operand {
                        Some(_) => {
                            return Err(AssemblerError::MalformedInstruction(line.to_string()))
                        }
                        None => {
                            assembler_output.instructions.push(MachineInstruction::ICmp);
                            assembler_output.text_segment_end += 1;
                        }
                    },
                    "fadd" => match operand {
                        Some(_) => {
                            return Err(AssemblerError::MalformedInstruction(line.to_string()))
                        }
                        None => {
                            assembler_output.instructions.push(MachineInstruction::FAdd);
                            assembler_output.text_segment_end += 1;
                        }
                    },
                    "fsub" => match operand {
                        Some(_) => {
                            return Err(AssemblerError::MalformedInstruction(line.to_string()))
                        }
                        None => {
                            assembler_output.instructions.push(MachineInstruction::FSub);
                            assembler_output.text_segment_end += 1;
                        }
                    },
                    "fmul" => match operand {
                        Some(_) => {
                            return Err(AssemblerError::MalformedInstruction(line.to_string()))
                        }
                        None => {
                            assembler_output.instructions.push(MachineInstruction::FMul);
                            assembler_output.text_segment_end += 1;
                        }
                    },
                    "fdiv" => match operand {
                        Some(_) => {
                            return Err(AssemblerError::MalformedInstruction(line.to_string()))
                        }
                        None => {
                            assembler_output.instructions.push(MachineInstruction::FDiv);
                            assembler_output.text_segment_end += 1;
                        }
                    },
                    "fcmp" => match operand {
                        Some(_) => {
                            return Err(AssemblerError::MalformedInstruction(line.to_string()))
                        }
                        None => {
                            assembler_output.instructions.push(MachineInstruction::FCmp);
                            assembler_output.text_segment_end += 1;
                        }
                    },
                    "ccmp" => match operand {
                        Some(_) => {
                            return Err(AssemblerError::MalformedInstruction(line.to_string()))
                        }
                        None => {
                            assembler_output.instructions.push(MachineInstruction::SCmp);
                            assembler_output.text_segment_end += 1;
                        }
                    },
                    "jmp" => match operand {
                        Some(operand) => {
                            assembler_output.instructions.push(MachineInstruction::Jmp(
                                Jmp::Unconditional,
                                parse_target(operand)?,
                            ));
                            assembler_output.text_segment_end += 1;
                        }
                        None => return Err(AssemblerError::MalformedInstruction(line.to_string())),
                    },
                    "je" => match operand {
                        Some(operand) => {
                            assembler_output
                                .instructions
                                .push(MachineInstruction::Jmp(Jmp::Equal, parse_target(operand)?));
                            assembler_output.text_segment_end += 1;
                        }
                        None => return Err(AssemblerError::MalformedInstruction(line.to_string())),
                    },
                    "jne" => match operand {
                        Some(operand) => {
                            assembler_output.instructions.push(MachineInstruction::Jmp(
                                Jmp::NotEqual,
                                parse_target(operand)?,
                            ));
                            assembler_output.text_segment_end += 1;
                        }
                        None => return Err(AssemblerError::MalformedInstruction(line.to_string())),
                    },
                    "jl" => match operand {
                        Some(operand) => {
                            assembler_output.instructions.push(MachineInstruction::Jmp(
                                Jmp::LessThan,
                                parse_target(operand)?,
                            ));
                            assembler_output.text_segment_end += 1;
                        }
                        None => return Err(AssemblerError::MalformedInstruction(line.to_string())),
                    },
                    "jg" => match operand {
                        Some(operand) => {
                            assembler_output.instructions.push(MachineInstruction::Jmp(
                                Jmp::GreaterThan,
                                parse_target(operand)?,
                            ));
                            assembler_output.text_segment_end += 1;
                        }
                        None => return Err(AssemblerError::MalformedInstruction(line.to_string())),
                    },
                    "jle" => match operand {
                        Some(operand) => {
                            assembler_output.instructions.push(MachineInstruction::Jmp(
                                Jmp::LessThanEqual,
                                parse_target(operand)?,
                            ));
                            assembler_output.text_segment_end += 1;
                        }
                        None => return Err(AssemblerError::MalformedInstruction(line.to_string())),
                    },
                    "jge" => match operand {
                        Some(operand) => {
                            assembler_output.instructions.push(MachineInstruction::Jmp(
                                Jmp::GreaterThanEqual,
                                parse_target(operand)?,
                            ));
                            assembler_output.text_segment_end += 1;
                        }
                        None => return Err(AssemblerError::MalformedInstruction(line.to_string())),
                    },
                    "lload" => match operand {
                        Some(_) => {
                            return Err(AssemblerError::MalformedInstruction(line.to_string()))
                        }
                        None => {
                            assembler_output
                                .instructions
                                .push(MachineInstruction::Load(None));
                            assembler_output.text_segment_end += 1;
                        }
                    },
                    "lstore" => match operand {
                        Some(_) => {
                            return Err(AssemblerError::MalformedInstruction(line.to_string()))
                        }
                        None => {
                            assembler_output
                                .instructions
                                .push(MachineInstruction::Store(None));
                            assembler_output.text_segment_end += 1;
                        }
                    },
                    "aload" => match operand {
                        Some(operand) => {
                            assembler_output
                                .instructions
                                .push(MachineInstruction::Load(Some(Data::Int(parse_address(
                                    operand,
                                )?))));
                            assembler_output.text_segment_end += 1;
                        }
                        None => return Err(AssemblerError::MalformedInstruction(line.to_string())),
                    },
                    "astore" => match operand {
                        Some(operand) => {
                            assembler_output
                                .instructions
                                .push(MachineInstruction::Store(Some(Data::Int(parse_address(
                                    operand,
                                )?))));
                            assembler_output.text_segment_end += 1;
                        }
                        None => return Err(AssemblerError::MalformedInstruction(line.to_string())),
                    },
                    "syscall" => match operand {
                        Some(operand) => {
                            assembler_output
                                .instructions
                                .push(MachineInstruction::Syscall(parse_syscall(operand)?));
                            assembler_output.text_segment_end += 1;
                        }
                        None => return Err(AssemblerError::MalformedInstruction(line.to_string())),
                    },
                    _ => return Err(AssemblerError::UnknownInstruction(operation.to_string())),
                }
            }
        }
    }
    Ok(assembler_output)
}

fn parse_char(raw_string: &str) -> Result<char, AssemblerError> {
    let mut chars = raw_string.chars();
    if chars.next() == Some('\'') {
        let c = chars.next();
        if let Some(c) = c {
            if c == '\\' {
                let c = chars.next();
                if chars.next() == Some('\'') && chars.next() == None {
                    return match c {
                        Some('n') => Ok('\n'),
                        Some('r') => Ok('\r'),
                        Some('t') => Ok('\t'),
                        Some('\\') => Ok('\\'),
                        Some('\'') => Ok('\''),
                        Some('0') => Ok('\0'),
                        _ => Err(AssemblerError::InvalidOperand(raw_string.to_string())),
                    };
                }
            } else if c != '\'' && chars.next() == Some('\'') && chars.next() == None {
                return Ok(c);
            }
        }
    }
    return Err(AssemblerError::InvalidOperand(raw_string.to_string()));
}

fn parse_word(operand: &str) -> Result<Data, AssemblerError> {
    if let Ok(operand) = operand.parse::<i64>() {
        Ok(Data::Int(operand))
    } else if let Ok(operand) = operand.parse::<f64>() {
        Ok(Data::Float(operand))
    } else {
        let formatted_char = parse_char(&operand)?;
        Ok(Data::Char(formatted_char))
    }
}

fn parse_address(raw_string: &str) -> Result<i64, AssemblerError> {
    Ok(raw_string
        .parse::<i64>()
        .map_err(|_| AssemblerError::InvalidOperand(raw_string.to_string()))?)
}

fn parse_target(raw_string: &str) -> Result<String, AssemblerError> {
    let target_regex = Regex::new(r"^([A-Za-z_][A-Za-z_0-9]+)$").unwrap();
    if let Some(captures) = target_regex.captures(raw_string) {
        if let Some(label) = captures.get(0) {
            return Ok(label.as_str().to_string());
        }
    }
    return Err(AssemblerError::InvalidOperand(raw_string.to_string()));
}

fn parse_label(raw_string: &str) -> Option<String> {
    let label_regex = Regex::new(r"^([A-Za-z_][A-Za-z_0-9]+):$").unwrap();
    if let Some(captures) = label_regex.captures(raw_string) {
        if let Some(label) = captures.get(1) {
            return Some(label.as_str().to_string());
        }
    }
    return None;
}

fn parse_syscall(raw_string: &str) -> Result<String, AssemblerError> {
    let target_regex = Regex::new(r"^([a-z]+)$").unwrap();
    if let Some(captures) = target_regex.captures(raw_string) {
        if let Some(label) = captures.get(0) {
            return Ok(label.as_str().to_string());
        }
    }
    return Err(AssemblerError::InvalidOperand(raw_string.to_string()));
}

pub enum AssemblerError {
    FileReadError(String),
    UnknownInstruction(String),
    InvalidOperand(String),
    MalformedInstruction(String),
}

impl Debug for AssemblerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::FileReadError(path) => {
                write!(f, "Failed to Read File: {}", path)
            }
            Self::MalformedInstruction(instruction) => {
                write!(f, "Malformed Instruction: {}", instruction)
            }
            Self::InvalidOperand(operand) => write!(f, "Invalid Operand: {}", operand),
            Self::UnknownInstruction(instruction) => {
                write!(f, "Unknown Instruction: {}", instruction)
            }
        }
    }
}
