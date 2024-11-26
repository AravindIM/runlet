use std::fmt::Debug;

use runlet::MachineInstruction;

pub struct Assembler {}

impl Assembler {
    pub fn new() -> Self {
        Self {}
    }

    pub fn assemble(&self, line: &str) -> Result<Option<MachineInstruction>, AssemblerError> {
        let instruction: Vec<String> = line
            .trim()
            .splitn(2, ' ')
            .map(|word| word.to_string())
            .collect();

        if let Some(operation) = instruction.get(0) {
            let operand = instruction.get(1);
            match operation.as_str() {
                "push" => match operand {
                    Some(operand) => Ok(Some(MachineInstruction::Push(self.parse_word(operand)?))),
                    None => Err(AssemblerError::MalformedInstruction(line.to_string())),
                },
                "pop" => match operand {
                    Some(_) => Err(AssemblerError::MalformedInstruction(line.to_string())),
                    None => Ok(Some(MachineInstruction::Pop)),
                },
                "iadd" => match operand {
                    Some(_) => Err(AssemblerError::MalformedInstruction(line.to_string())),
                    None => Ok(Some(MachineInstruction::IAdd)),
                },
                "isub" => match operand {
                    Some(_) => Err(AssemblerError::MalformedInstruction(line.to_string())),
                    None => Ok(Some(MachineInstruction::ISub)),
                },
                "imul" => match operand {
                    Some(_) => Err(AssemblerError::MalformedInstruction(line.to_string())),
                    None => Ok(Some(MachineInstruction::IMul)),
                },
                "idiv" => match operand {
                    Some(_) => Err(AssemblerError::MalformedInstruction(line.to_string())),
                    None => Ok(Some(MachineInstruction::IDiv)),
                },
                "imod" => match operand {
                    Some(_) => Err(AssemblerError::MalformedInstruction(line.to_string())),
                    None => Ok(Some(MachineInstruction::IMod)),
                },
                "icmp" => match operand {
                    Some(_) => Err(AssemblerError::MalformedInstruction(line.to_string())),
                    None => Ok(Some(MachineInstruction::ICmp)),
                },
                "fadd" => match operand {
                    Some(_) => Err(AssemblerError::MalformedInstruction(line.to_string())),
                    None => Ok(Some(MachineInstruction::FAdd)),
                },
                "fsub" => match operand {
                    Some(_) => Err(AssemblerError::MalformedInstruction(line.to_string())),
                    None => Ok(Some(MachineInstruction::FSub)),
                },
                "fmul" => match operand {
                    Some(_) => Err(AssemblerError::MalformedInstruction(line.to_string())),
                    None => Ok(Some(MachineInstruction::FMul)),
                },
                "fdiv" => match operand {
                    Some(_) => Err(AssemblerError::MalformedInstruction(line.to_string())),
                    None => Ok(Some(MachineInstruction::FDiv)),
                },
                "fcmp" => match operand {
                    Some(_) => Err(AssemblerError::MalformedInstruction(line.to_string())),
                    None => Ok(Some(MachineInstruction::FCmp)),
                },
                "scmp" => match operand {
                    Some(_) => Err(AssemblerError::MalformedInstruction(line.to_string())),
                    None => Ok(Some(MachineInstruction::SCmp)),
                },
                "jmp" => match operand {
                    Some(operand) => {
                        Ok(Some(MachineInstruction::Jmp(self.parse_address(operand)?)))
                    }
                    None => Err(AssemblerError::MalformedInstruction(line.to_string())),
                },
                _ => Err(AssemblerError::UnknownInstruction(operation.to_string())),
            }
        } else {
            Ok(None)
        }
    }

    fn parse_string(&self, raw_string: &str) -> Result<String, AssemblerError> {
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
                        return Err(AssemblerError::InvalidOperand(raw_string.to_string()));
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
                            _ => {
                                return Err(AssemblerError::InvalidOperand(raw_string.to_string()))
                            }
                        }
                    } else if c == '"' {
                        parse_state = ParseState::AfterQuote;
                    } else {
                        result.push(c);
                    }
                }
                ParseState::AfterQuote => {
                    return Err(AssemblerError::InvalidOperand(raw_string.to_string()));
                }
            }
        }
        match parse_state {
            ParseState::AfterQuote => Ok(result),
            _ => Err(AssemblerError::InvalidOperand(raw_string.to_string()).into()),
        }
    }

    fn parse_word(&self, operand: &str) -> Result<String, AssemblerError> {
        if operand.parse::<f64>().is_ok() {
            Ok(operand.to_string())
        } else {
            let formatted_string = self.parse_string(&operand)?;
            Ok(formatted_string)
        }
    }

    fn parse_address(&self, raw_string: &str) -> Result<usize, AssemblerError> {
        raw_string
            .parse::<usize>()
            .map_err(|_| AssemblerError::InvalidOperand(raw_string.to_string()))
    }
}

pub enum AssemblerError {
    UnknownInstruction(String),
    InvalidOperand(String),
    MalformedInstruction(String),
}
impl Debug for AssemblerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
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
