use core::fmt;
use std::{fmt::Debug, ops::Rem, str::FromStr};

use num_traits::Num;

const DEFAULT_STACK_SIZE: usize = 1048576;

pub struct Machine {
    pc: usize,
    stack_pointer: Option<usize>,
    text_segment: Vec<MachineInstruction>,
    stack: Vec<String>,
}

impl Machine {
    pub fn new() -> Machine {
        Machine {
            pc: 0,
            stack_pointer: None,
            text_segment: vec![],
            stack: vec!["".to_string(); DEFAULT_STACK_SIZE],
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

    fn push(&mut self, word: String) -> Result<(), MachineException> {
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

    fn pop(&mut self) -> Result<String, MachineException> {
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

    fn add<T: Num + Debug + FromStr>(&mut self) -> Result<(), MachineException> {
        let op1 = self.pop()?.parse::<T>();
        let op2 = self.pop()?.parse::<T>();
        if let (Ok(op1), Ok(op2)) = (op1, op2) {
            let result = op1 + op2;
            self.push(format!("{:?}", result))?;
            Ok(())
        } else {
            Err(MachineException::MalformedOperand)
        }
    }

    fn sub<T: Num + Debug + FromStr>(&mut self) -> Result<(), MachineException> {
        let op1 = self.pop()?.parse::<T>();
        let op2 = self.pop()?.parse::<T>();
        if let (Ok(op1), Ok(op2)) = (op1, op2) {
            let result = op1 - op2;
            self.push(format!("{:?}", result))?;
            Ok(())
        } else {
            Err(MachineException::MalformedOperand)
        }
    }

    fn mul<T: Num + Debug + FromStr>(&mut self) -> Result<(), MachineException> {
        let op1 = self.pop()?.parse::<T>();
        let op2 = self.pop()?.parse::<T>();
        if let (Ok(op1), Ok(op2)) = (op1, op2) {
            let result = op1 * op2;
            self.push(format!("{:?}", result))?;
            Ok(())
        } else {
            Err(MachineException::MalformedOperand)
        }
    }

    fn div<T: Num + Debug + FromStr>(&mut self) -> Result<(), MachineException> {
        let op1 = self.pop()?.parse::<T>();
        let op2 = self.pop()?.parse::<T>();
        let zero = "0".parse::<T>();
        if let (Ok(op1), Ok(op2), Ok(zero)) = (op1, op2, zero) {
            if op2 != zero {
                let result = op1 / op2;
                self.push(format!("{:?}", result))?;
                Ok(())
            } else {
                Err(MachineException::Arithmetic)
            }
        } else {
            Err(MachineException::MalformedOperand)
        }
    }

    fn rem<T: Num + Rem + Debug + FromStr>(&mut self) -> Result<(), MachineException> {
        let op1 = self.pop()?.parse::<T>();
        let op2 = self.pop()?.parse::<T>();
        if let (Ok(op1), Ok(op2)) = (op1, op2) {
            let result = op1 % op2;
            self.push(format!("{:?}", result))?;
            Ok(())
        } else {
            Err(MachineException::MalformedOperand)
        }
    }

    fn ncmp<T: Num + PartialOrd + Debug + FromStr>(&mut self) -> Result<(), MachineException> {
        let op1 = self.pop()?.parse::<T>();
        let op2 = self.pop()?.parse::<T>();
        if let (Ok(op1), Ok(op2)) = (op1, op2) {
            if op1 == op2 {
                self.push(format!("{}", 0))?;
            } else if op1 > op2 {
                self.push(format!("{}", 1))?;
            } else {
                self.push(format!("{}", -1))?;
            }
            Ok(())
        } else {
            Err(MachineException::MalformedOperand)
        }
    }

    fn scmp(&mut self) -> Result<(), MachineException> {
        let op1 = self.pop()?;
        let op2 = self.pop()?;
        if op1 == op2 {
            self.push(format!("{}", 0))?;
        } else {
            self.push(format!("{}", 1))?;
        }
        Ok(())
    }

    fn jmp(&mut self, address: usize) -> Result<(), MachineException> {
        if address < self.text_segment_end() {
            self.pc = address;
            Ok(())
        } else {
            Err(MachineException::SegmentationFault)
        }
    }

    pub fn execute_instruction(
        &mut self,
        instruction: &MachineInstruction,
    ) -> Result<Option<String>, MachineException> {
        let mut result: Option<String> = None;
        self.append_to_text(instruction);
        while self.pc < self.text_segment_end() {
            match self.current_instruction()? {
                MachineInstruction::Push(word) => {
                    self.push(word.to_string())?;
                    result = None;
                    self.pc += 1;
                }
                MachineInstruction::Pop => {
                    result = Some(self.pop()?);
                    self.pc += 1;
                }
                MachineInstruction::IAdd => {
                    self.add::<i64>()?;
                    result = None;
                    self.pc += 1;
                }
                MachineInstruction::ISub => {
                    self.sub::<i64>()?;
                    result = None;
                    self.pc += 1;
                }
                MachineInstruction::IMul => {
                    self.mul::<i64>()?;
                    result = None;
                    self.pc += 1;
                }
                MachineInstruction::IDiv => {
                    self.div::<i64>()?;
                    result = None;
                    self.pc += 1;
                }
                MachineInstruction::IMod => {
                    self.rem::<i64>()?;
                    result = None;
                    self.pc += 1;
                }
                MachineInstruction::ICmp => {
                    self.ncmp::<i64>()?;
                    result = None;
                    self.pc += 1;
                }
                MachineInstruction::FAdd => {
                    self.add::<f64>()?;
                    result = None;
                    self.pc += 1;
                }
                MachineInstruction::FSub => {
                    self.sub::<f64>()?;
                    result = None;
                    self.pc += 1;
                }
                MachineInstruction::FMul => {
                    self.mul::<f64>()?;
                    result = None;
                    self.pc += 1;
                }
                MachineInstruction::FDiv => {
                    self.div::<f64>()?;
                    result = None;
                    self.pc += 1;
                }
                MachineInstruction::FCmp => {
                    self.ncmp::<f64>()?;
                    result = None;
                    self.pc += 1;
                }
                MachineInstruction::SCmp => {
                    self.scmp()?;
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

impl fmt::Debug for Machine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.stack.iter().rev()).finish()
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
    Push(String),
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
    Jmp(usize),
}
