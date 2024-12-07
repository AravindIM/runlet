use std::fmt::Debug;

use runlet::{Data, Jmp, MachineInstruction};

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
                "ccmp" => match operand {
                    Some(_) => Err(AssemblerError::MalformedInstruction(line.to_string())),
                    None => Ok(Some(MachineInstruction::SCmp)),
                },
                "jmp" => match operand {
                    Some(operand) => Ok(Some(MachineInstruction::Jmp(
                        Jmp::Unconditional,
                        Data::Int(self.parse_address(operand)?),
                    ))),
                    None => Err(AssemblerError::MalformedInstruction(line.to_string())),
                },
                "je" => match operand {
                    Some(operand) => Ok(Some(MachineInstruction::Jmp(
                        Jmp::Equal,
                        Data::Int(self.parse_address(operand)?),
                    ))),
                    None => Err(AssemblerError::MalformedInstruction(line.to_string())),
                },
                "jne" => match operand {
                    Some(operand) => Ok(Some(MachineInstruction::Jmp(
                        Jmp::NotEqual,
                        Data::Int(self.parse_address(operand)?),
                    ))),
                    None => Err(AssemblerError::MalformedInstruction(line.to_string())),
                },
                "jl" => match operand {
                    Some(operand) => Ok(Some(MachineInstruction::Jmp(
                        Jmp::LessThan,
                        Data::Int(self.parse_address(operand)?),
                    ))),
                    None => Err(AssemblerError::MalformedInstruction(line.to_string())),
                },
                "jg" => match operand {
                    Some(operand) => Ok(Some(MachineInstruction::Jmp(
                        Jmp::GreaterThan,
                        Data::Int(self.parse_address(operand)?),
                    ))),
                    None => Err(AssemblerError::MalformedInstruction(line.to_string())),
                },
                "jle" => match operand {
                    Some(operand) => Ok(Some(MachineInstruction::Jmp(
                        Jmp::LessThanEqual,
                        Data::Int(self.parse_address(operand)?),
                    ))),
                    None => Err(AssemblerError::MalformedInstruction(line.to_string())),
                },
                "jge" => match operand {
                    Some(operand) => Ok(Some(MachineInstruction::Jmp(
                        Jmp::GreaterThanEqual,
                        Data::Int(self.parse_address(operand)?),
                    ))),
                    None => Err(AssemblerError::MalformedInstruction(line.to_string())),
                },
                "lload" => match operand {
                    Some(_) => Err(AssemblerError::MalformedInstruction(line.to_string())),
                    None => Ok(Some(MachineInstruction::Load(None))),
                },
                "lstore" => match operand {
                    Some(_) => Err(AssemblerError::MalformedInstruction(line.to_string())),
                    None => Ok(Some(MachineInstruction::Store(None))),
                },
                "aload" => match operand {
                    Some(operand) => Ok(Some(MachineInstruction::Load(Some(Data::Int(
                        self.parse_address(operand)?,
                    ))))),
                    None => Err(AssemblerError::MalformedInstruction(line.to_string())),
                },
                "astore" => match operand {
                    Some(operand) => Ok(Some(MachineInstruction::Store(Some(Data::Int(
                        self.parse_address(operand)?,
                    ))))),
                    None => Err(AssemblerError::MalformedInstruction(line.to_string())),
                },
                _ => Err(AssemblerError::UnknownInstruction(operation.to_string())),
            }
        } else {
            Ok(None)
        }
    }

    fn parse_char(&self, raw_string: &str) -> Result<char, AssemblerError> {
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

    fn parse_word(&self, operand: &str) -> Result<Data, AssemblerError> {
        if let Ok(operand) = operand.parse::<i64>() {
            Ok(Data::Int(operand))
        } else if let Ok(operand) = operand.parse::<f64>() {
            Ok(Data::Float(operand))
        } else {
            let formatted_char = self.parse_char(&operand)?;
            Ok(Data::Char(formatted_char))
        }
    }

    fn parse_address(&self, raw_string: &str) -> Result<i64, AssemblerError> {
        Ok(raw_string
            .parse::<i64>()
            .map_err(|_| AssemblerError::InvalidOperand(raw_string.to_string()))?)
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
