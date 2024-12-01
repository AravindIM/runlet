use std::fmt::{Debug, Display};

use num_traits::ToPrimitive;

const DEFAULT_STACK_SIZE: usize = 1048576;

pub struct Machine {
    pc: usize,
    stack_pointer: Option<usize>,
    text_segment: Vec<MachineInstruction>,
    stack: Vec<Data>,
}

impl Machine {
    pub fn new() -> Machine {
        Machine {
            pc: 0,
            stack_pointer: None,
            text_segment: vec![],
            stack: vec![Data::Null; DEFAULT_STACK_SIZE],
        }
    }

    fn append_to_text(&mut self, instruction: &MachineInstruction) {
        self.text_segment.push(instruction.clone());
        self.pc = self.text_segment_end() - 1;
    }

    fn current_instruction(&self) -> Result<MachineInstruction, MachineException> {
        self.text_segment
            .get(self.pc)
            .ok_or(MachineException::SegmentationFault)
            .cloned()
    }

    pub fn text_segment_end(&self) -> usize {
        self.text_segment.len()
    }

    fn push(&mut self, word: Data) -> Result<(), MachineException> {
        match self.stack_pointer {
            Some(top) => {
                let next = top + 1;
                if next < self.stack.len() {
                    self.stack_pointer = Some(next);
                    self.stack[next] = word;
                    Ok(())
                } else {
                    Err(MachineException::StackOverflow)
                }
            }
            None => {
                self.stack_pointer = Some(0);
                self.stack[0] = word;
                Ok(())
            }
        }
    }

    fn pop(&mut self) -> Result<Data, MachineException> {
        match self.stack_pointer {
            Some(top) => {
                let result = self.stack[top].clone();
                if top == 0 {
                    self.stack_pointer = None;
                } else {
                    self.stack_pointer = Some(top - 1);
                }
                Ok(result)
            }
            None => Err(MachineException::StackUnderflow),
        }
    }

    fn add(&mut self, is_float: bool) -> Result<(), MachineException> {
        let op1 = self.pop()?;
        let op2 = self.pop()?;
        if is_float == true {
            if let (Data::Float(op1), Data::Float(op2)) = (op1, op2) {
                let result = op1 + op2;
                self.push(Data::Float(result))?;
                Ok(())
            } else {
                Err(MachineException::MalformedOperand)
            }
        } else {
            if let (Data::Int(op1), Data::Int(op2)) = (op1, op2) {
                let result = op1 + op2;
                self.push(Data::Int(result))?;
                Ok(())
            } else {
                Err(MachineException::MalformedOperand)
            }
        }
    }

    fn sub(&mut self, is_float: bool) -> Result<(), MachineException> {
        let op1 = self.pop()?;
        let op2 = self.pop()?;
        if is_float == true {
            if let (Data::Float(op1), Data::Float(op2)) = (op1, op2) {
                let result = op1 - op2;
                self.push(Data::Float(result))?;
                Ok(())
            } else {
                Err(MachineException::MalformedOperand)
            }
        } else {
            if let (Data::Int(op1), Data::Int(op2)) = (op1, op2) {
                let result = op1 - op2;
                self.push(Data::Int(result))?;
                Ok(())
            } else {
                Err(MachineException::MalformedOperand)
            }
        }
    }

    fn mul(&mut self, is_float: bool) -> Result<(), MachineException> {
        let op1 = self.pop()?;
        let op2 = self.pop()?;
        if is_float == true {
            if let (Data::Float(op1), Data::Float(op2)) = (op1, op2) {
                let result = op1 * op2;
                self.push(Data::Float(result))?;
                Ok(())
            } else {
                Err(MachineException::MalformedOperand)
            }
        } else {
            if let (Data::Int(op1), Data::Int(op2)) = (op1, op2) {
                let result = op1 * op2;
                self.push(Data::Int(result))?;
                Ok(())
            } else {
                Err(MachineException::MalformedOperand)
            }
        }
    }

    fn div(&mut self, is_float: bool) -> Result<(), MachineException> {
        let op1 = self.pop()?;
        let op2 = self.pop()?;
        if is_float == true {
            if let (Data::Float(op1), Data::Float(op2)) = (op1, op2) {
                if op2 != 0.0 {
                    let result = op1 / op2;
                    self.push(Data::Float(result))?;
                    Ok(())
                } else {
                    Err(MachineException::Arithmetic)
                }
            } else {
                Err(MachineException::MalformedOperand)
            }
        } else {
            if let (Data::Int(op1), Data::Int(op2)) = (op1, op2) {
                if op2 != 0 {
                    let result = op1 / op2;
                    self.push(Data::Int(result))?;
                    Ok(())
                } else {
                    Err(MachineException::Arithmetic)
                }
            } else {
                Err(MachineException::MalformedOperand)
            }
        }
    }

    fn rem(&mut self) -> Result<(), MachineException> {
        let op1 = self.pop()?;
        let op2 = self.pop()?;
        if let (Data::Int(op1), Data::Int(op2)) = (op1, op2) {
            if op2 != 0 {
                let result = op1 % op2;
                self.push(Data::Int(result))?;
                Ok(())
            } else {
                Err(MachineException::Arithmetic)
            }
        } else {
            Err(MachineException::MalformedOperand)
        }
    }

    fn ncmp(&mut self, is_float: bool) -> Result<(), MachineException> {
        let op1 = self.pop()?;
        let op2 = self.pop()?;
        if is_float == true {
            if let (Data::Float(op1), Data::Float(op2)) = (op1, op2) {
                if op1 == op2 {
                    self.push(Data::Int(0))?;
                } else if op1 > op2 {
                    self.push(Data::Int(1))?;
                } else {
                    self.push(Data::Int(-1))?;
                }
                Ok(())
            } else {
                Err(MachineException::MalformedOperand)
            }
        } else {
            if let (Data::Int(op1), Data::Int(op2)) = (op1, op2) {
                if op1 == op2 {
                    self.push(Data::Int(0))?;
                } else if op1 > op2 {
                    self.push(Data::Int(1))?;
                } else {
                    self.push(Data::Int(-1))?;
                }
                Ok(())
            } else {
                Err(MachineException::MalformedOperand)
            }
        }
    }

    fn ccmp(&mut self) -> Result<(), MachineException> {
        let op1 = self.pop()?;
        let op2 = self.pop()?;
        if let (Data::Char(op1), Data::Char(op2)) = (op1, op2) {
            if op1 == op2 {
                self.push(Data::Int(0))?;
            } else if op1 > op2 {
                self.push(Data::Int(1))?;
            } else {
                self.push(Data::Int(-1))?;
            }
            Ok(())
        } else {
            Err(MachineException::MalformedOperand)
        }
    }

    fn jmp(&mut self, address: Data) -> Result<(), MachineException> {
        match address {
            Data::Int(address) => match address.to_usize() {
                Some(address) => {
                    if address < self.text_segment_end() {
                        self.pc = address;
                        Ok(())
                    } else {
                        Err(MachineException::SegmentationFault)
                    }
                }
                None => Err(MachineException::SegmentationFault),
            },
            _ => Err(MachineException::SegmentationFault),
        }
    }

    pub fn execute_instruction(
        &mut self,
        instruction: &MachineInstruction,
    ) -> Result<Option<Data>, MachineException> {
        let mut result: Option<Data> = None;
        self.append_to_text(instruction);
        while self.pc < self.text_segment_end() {
            match self.current_instruction()? {
                MachineInstruction::Push(word) => {
                    self.push(word)?;
                    result = None;
                    self.pc += 1;
                }
                MachineInstruction::Pop => {
                    result = Some(self.pop()?);
                    self.pc += 1;
                }
                MachineInstruction::IAdd => {
                    self.add(false)?;
                    result = None;
                    self.pc += 1;
                }
                MachineInstruction::ISub => {
                    self.sub(false)?;
                    result = None;
                    self.pc += 1;
                }
                MachineInstruction::IMul => {
                    self.mul(false)?;
                    result = None;
                    self.pc += 1;
                }
                MachineInstruction::IDiv => {
                    self.div(false)?;
                    result = None;
                    self.pc += 1;
                }
                MachineInstruction::IMod => {
                    self.rem()?;
                    result = None;
                    self.pc += 1;
                }
                MachineInstruction::ICmp => {
                    self.ncmp(false)?;
                    result = None;
                    self.pc += 1;
                }
                MachineInstruction::FAdd => {
                    self.add(true)?;
                    result = None;
                    self.pc += 1;
                }
                MachineInstruction::FSub => {
                    self.sub(true)?;
                    result = None;
                    self.pc += 1;
                }
                MachineInstruction::FMul => {
                    self.mul(true)?;
                    result = None;
                    self.pc += 1;
                }
                MachineInstruction::FDiv => {
                    self.div(true)?;
                    result = None;
                    self.pc += 1;
                }
                MachineInstruction::FCmp => {
                    self.ncmp(true)?;
                    result = None;
                    self.pc += 1;
                }
                MachineInstruction::SCmp => {
                    self.ccmp()?;
                    result = None;
                    self.pc += 1;
                }
                MachineInstruction::Jmp(address) => {
                    self.jmp(address)?;
                    result = None;
                }
            }
        }
        Ok(result)
    }
}

pub enum MachineException {
    StackUnderflow,
    StackOverflow,
    MalformedOperand,
    Arithmetic,
    SegmentationFault,
}

impl Debug for MachineException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StackUnderflow => write!(f, "Stack Underflow Exception"),
            Self::StackOverflow => write!(f, "Stack Overflow Exception"),
            Self::MalformedOperand => write!(f, "Malformed Operand Exception"),
            Self::Arithmetic => write!(f, "Arithmetic Exception"),
            Self::SegmentationFault => write!(f, "Segmentation Fault"),
        }
    }
}

#[derive(Clone)]
pub enum MachineInstruction {
    Push(Data),
    Pop,
    IAdd,
    ISub,
    IMul,
    IDiv,
    IMod,
    ICmp,
    FAdd,
    FSub,
    FMul,
    FDiv,
    FCmp,
    SCmp,
    Jmp(Data),
}

#[derive(Clone)]
pub enum Data {
    Null,
    Int(i64),
    Float(f64),
    Char(char),
}

impl Display for Data {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Null => write!(f, "0"),
            Self::Int(value) => write!(f, "{}", value),
            Self::Float(value) => write!(f, "{:?}", value),
            Self::Char(value) => {
                let c = match &value {
                    '\n' => "\\n",
                    '\r' => "\\r",
                    '\t' => "\\t",
                    '\\' => "\\",
                    '\'' => "\\'",
                    '\0' => "\\0",
                    _ => &value.to_string(),
                };
                write!(f, "'{}'", c)
            }
        }
    }
}
