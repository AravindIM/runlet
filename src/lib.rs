use core::fmt;
use std::{fmt::Debug, ops::Rem, str::FromStr};

use num_traits::Num;

pub struct Machine {
    stack: Vec<String>,
}

impl Machine {
    pub fn new() -> Machine {
        Machine { stack: vec![] }
    }

    fn push(&mut self, word: String) {
        self.stack.push(word);
    }

    fn pop(&mut self) -> Result<String, MachineException> {
        self.stack.pop().ok_or(MachineException::StackUnderflow)
    }

    fn add<T: Num + Debug + FromStr>(&mut self) -> Result<(), MachineException> {
        let op1 = self.pop()?.parse::<T>();
        let op2 = self.pop()?.parse::<T>();
        if let (Ok(op1), Ok(op2)) = (op1, op2) {
            let result = op1 + op2;
            self.push(format!("{:?}", result));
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
            self.push(format!("{:?}", result));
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
            self.push(format!("{:?}", result));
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
                self.push(format!("{:?}", result));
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
            self.push(format!("{:?}", result));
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
                self.push(format!("{}", 0));
            } else if op1 > op2 {
                self.push(format!("{}", 1));
            } else {
                self.push(format!("{}", -1));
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
            self.push(format!("{}", 0));
        } else {
            self.push(format!("{}", 1));
        }
        Ok(())
    }

    pub fn execute_instruction(
        &mut self,
        instruction: &MachineInstruction,
    ) -> Result<Option<String>, MachineException> {
        match instruction {
            MachineInstruction::Push(word) => {
                self.push(word.to_string());
                Ok(None)
            }
            MachineInstruction::Pop => Ok(Some(self.pop()?)),
            MachineInstruction::IAdd => {
                self.add::<i64>()?;
                Ok(None)
            }
            MachineInstruction::ISub => {
                self.sub::<i64>()?;
                Ok(None)
            }
            MachineInstruction::IMul => {
                self.mul::<i64>()?;
                Ok(None)
            }
            MachineInstruction::IDiv => {
                self.div::<i64>()?;
                Ok(None)
            }
            MachineInstruction::IMod => {
                self.rem::<i64>()?;
                Ok(None)
            }
            MachineInstruction::ICmp => {
                self.ncmp::<i64>()?;
                Ok(None)
            }
            MachineInstruction::FAdd => {
                self.add::<f64>()?;
                Ok(None)
            }
            MachineInstruction::FSub => {
                self.sub::<f64>()?;
                Ok(None)
            }
            MachineInstruction::FMul => {
                self.mul::<f64>()?;
                Ok(None)
            }
            MachineInstruction::FDiv => {
                self.div::<f64>()?;
                Ok(None)
            }
            MachineInstruction::FCmp => {
                self.ncmp::<f64>()?;
                Ok(None)
            }
            MachineInstruction::SCmp => {
                self.scmp()?;
                Ok(None)
            }
        }
    }
}

impl fmt::Debug for Machine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.stack.iter().rev()).finish()
    }
}

pub enum MachineException {
    StackUnderflow,
    MalformedInstruction,
    MalformedOperand,
    UnknownInstruction,
    Arithmetic,
}

impl Debug for MachineException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StackUnderflow => write!(f, "Stack Underflow Exception"),
            Self::MalformedInstruction => write!(f, "Malformed Instruction Exception"),
            Self::MalformedOperand => write!(f, "Malformed Operand Exception"),
            Self::UnknownInstruction => write!(f, "Unknown Instruction Exception"),
            Self::Arithmetic => write!(f, "Arithmetic Exception"),
        }
    }
}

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
}
