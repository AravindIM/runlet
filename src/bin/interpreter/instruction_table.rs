use std::{collections::HashMap, fmt::Debug, ops::Rem, str::FromStr};

use crate::parser::parse_string;
use num_traits::Num;
use runlet::{Machine, MachineException};

use crate::operation::Operation;

pub struct InstructionTable(HashMap<String, Operation>);

impl InstructionTable {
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

    pub fn find(&self, name: &str) -> Option<&Operation> {
        self.0.get(name)
    }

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
}
