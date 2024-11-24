use std::collections::HashMap;

use crate::parser::parse_string;
use runlet::{MachineException, MachineInstruction};

use crate::operation::Operation;

pub struct InstructionTable(HashMap<String, Operation>);

impl InstructionTable {
    pub fn new() -> Self {
        let mut instruction_table = Self(HashMap::new());
        instruction_table.insert(Operation::new("push".to_string(), Self::push));
        instruction_table.insert(Operation::new("pop".to_string(), Self::pop));
        instruction_table.insert(Operation::new("iadd".to_string(), Self::iadd));
        instruction_table.insert(Operation::new("isub".to_string(), Self::isub));
        instruction_table.insert(Operation::new("imul".to_string(), Self::imul));
        instruction_table.insert(Operation::new("idiv".to_string(), Self::idiv));
        instruction_table.insert(Operation::new("imod".to_string(), Self::imod));
        instruction_table.insert(Operation::new("icmp".to_string(), Self::icmp));
        instruction_table.insert(Operation::new("fadd".to_string(), Self::fadd));
        instruction_table.insert(Operation::new("fsub".to_string(), Self::fsub));
        instruction_table.insert(Operation::new("fmul".to_string(), Self::fmul));
        instruction_table.insert(Operation::new("fdiv".to_string(), Self::fdiv));
        instruction_table.insert(Operation::new("fcmp".to_string(), Self::fcmp));
        instruction_table.insert(Operation::new("scmp".to_string(), Self::scmp));
        return instruction_table;
    }

    fn insert(&mut self, op: Operation) {
        self.0.insert(op.to_string(), op);
    }

    pub fn find(&self, name: &str) -> Option<&Operation> {
        self.0.get(name)
    }

    fn push(operand: Option<String>) -> Result<MachineInstruction, MachineException> {
        match operand {
            Some(operand) => {
                if operand.parse::<f64>().is_ok() {
                    Ok(MachineInstruction::Push(operand))
                } else {
                    let formatted_string = parse_string(&operand)?;
                    Ok(MachineInstruction::Push(formatted_string))
                }
            }
            None => Err(MachineException::MalformedInstruction),
        }
    }

    fn pop(operand: Option<String>) -> Result<MachineInstruction, MachineException> {
        match operand {
            Some(_) => Err(MachineException::MalformedInstruction),
            None => Ok(MachineInstruction::Pop),
        }
    }

    fn iadd(operand: Option<String>) -> Result<MachineInstruction, MachineException> {
        match operand {
            Some(_) => Err(MachineException::MalformedInstruction),
            None => Ok(MachineInstruction::IAdd),
        }
    }

    fn isub(operand: Option<String>) -> Result<MachineInstruction, MachineException> {
        match operand {
            Some(_) => Err(MachineException::MalformedInstruction),
            None => Ok(MachineInstruction::ISub),
        }
    }

    fn imul(operand: Option<String>) -> Result<MachineInstruction, MachineException> {
        match operand {
            Some(_) => Err(MachineException::MalformedInstruction),
            None => Ok(MachineInstruction::IMul),
        }
    }

    fn idiv(operand: Option<String>) -> Result<MachineInstruction, MachineException> {
        match operand {
            Some(_) => Err(MachineException::MalformedInstruction),
            None => Ok(MachineInstruction::IDiv),
        }
    }

    fn imod(operand: Option<String>) -> Result<MachineInstruction, MachineException> {
        match operand {
            Some(_) => Err(MachineException::MalformedInstruction),
            None => Ok(MachineInstruction::IMod),
        }
    }

    fn icmp(operand: Option<String>) -> Result<MachineInstruction, MachineException> {
        match operand {
            Some(_) => Err(MachineException::MalformedInstruction),
            None => Ok(MachineInstruction::ICmp),
        }
    }

    fn fadd(operand: Option<String>) -> Result<MachineInstruction, MachineException> {
        match operand {
            Some(_) => Err(MachineException::MalformedInstruction),
            None => Ok(MachineInstruction::FAdd),
        }
    }

    fn fsub(operand: Option<String>) -> Result<MachineInstruction, MachineException> {
        match operand {
            Some(_) => Err(MachineException::MalformedInstruction),
            None => Ok(MachineInstruction::FSub),
        }
    }

    fn fmul(operand: Option<String>) -> Result<MachineInstruction, MachineException> {
        match operand {
            Some(_) => Err(MachineException::MalformedInstruction),
            None => Ok(MachineInstruction::FMul),
        }
    }

    fn fdiv(operand: Option<String>) -> Result<MachineInstruction, MachineException> {
        match operand {
            Some(_) => Err(MachineException::MalformedInstruction),
            None => Ok(MachineInstruction::FDiv),
        }
    }

    fn fcmp(operand: Option<String>) -> Result<MachineInstruction, MachineException> {
        match operand {
            Some(_) => Err(MachineException::MalformedInstruction),
            None => Ok(MachineInstruction::FCmp),
        }
    }

    fn scmp(operand: Option<String>) -> Result<MachineInstruction, MachineException> {
        match operand {
            Some(_) => Err(MachineException::MalformedInstruction),
            None => Ok(MachineInstruction::SCmp),
        }
    }
}
