use std::{
    collections::HashMap,
    fmt::{Debug, Display},
};

const DEFAULT_STACK_SIZE: usize = 1048576;
const DEFAULT_HEAP_SIZE: usize = 268435456;
const CMP_EQUAL: i64 = 0;
const CMP_LESS_THAN: i64 = -1;
const CMP_GREATER_THAN: i64 = 1;

pub struct Machine {
    pc: usize,
    stack_pointer: Option<usize>,
    text_segment: Vec<MachineInstruction>,
    stack: Vec<Data>,
    heap: Vec<Data>,
    jmp_table: HashMap<String, usize>,
}

impl Machine {
    pub fn new() -> Machine {
        Machine {
            pc: 0,
            stack_pointer: None,
            text_segment: vec![],
            stack: vec![Data::Int(0); DEFAULT_STACK_SIZE],
            heap: vec![Data::Int(0); DEFAULT_HEAP_SIZE],
            jmp_table: HashMap::new(),
        }
    }

    pub fn append_to_text(&mut self, instructions: Vec<MachineInstruction>) {
        for instruction in instructions {
            self.text_segment.push(instruction.clone());
        }
    }

    pub fn append_to_jmp_table(&mut self, jmp_table: HashMap<String, usize>) {
        self.jmp_table.extend(jmp_table);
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
        if is_float == true {
            let op1 = self.pop()?.to_float();
            let op2 = self.pop()?.to_float();
            let result = op1 + op2;
            self.push(Data::Float(result))?;
            Ok(())
        } else {
            let op1 = self.pop()?.to_int();
            let op2 = self.pop()?.to_int();
            let result = op1 + op2;
            self.push(Data::Int(result))?;
            Ok(())
        }
    }

    fn sub(&mut self, is_float: bool) -> Result<(), MachineException> {
        if is_float == true {
            let op1 = self.pop()?.to_float();
            let op2 = self.pop()?.to_float();
            let result = op1 - op2;
            self.push(Data::Float(result))?;
            Ok(())
        } else {
            let op1 = self.pop()?.to_int();
            let op2 = self.pop()?.to_int();
            let result = op1 - op2;
            self.push(Data::Int(result))?;
            Ok(())
        }
    }

    fn mul(&mut self, is_float: bool) -> Result<(), MachineException> {
        if is_float == true {
            let op1 = self.pop()?.to_float();
            let op2 = self.pop()?.to_float();
            let result = op1 * op2;
            self.push(Data::Float(result))?;
            Ok(())
        } else {
            let op1 = self.pop()?.to_int();
            let op2 = self.pop()?.to_int();
            let result = op1 * op2;
            self.push(Data::Int(result))?;
            Ok(())
        }
    }

    fn div(&mut self, is_float: bool) -> Result<(), MachineException> {
        if is_float == true {
            let op1 = self.pop()?.to_float();
            let op2 = self.pop()?.to_float();
            if op2 != 0.0 {
                let result = op1 / op2;
                self.push(Data::Float(result))?;
                Ok(())
            } else {
                Err(MachineException::Arithmetic)
            }
        } else {
            let op1 = self.pop()?.to_int();
            let op2 = self.pop()?.to_int();
            if op2 != 0 {
                let result = op1 / op2;
                self.push(Data::Int(result))?;
                Ok(())
            } else {
                Err(MachineException::Arithmetic)
            }
        }
    }

    fn rem(&mut self) -> Result<(), MachineException> {
        let op1 = self.pop()?.to_int();
        let op2 = self.pop()?.to_int();
        if op2 != 0 {
            let result = op1 % op2;
            self.push(Data::Int(result))?;
            Ok(())
        } else {
            Err(MachineException::Arithmetic)
        }
    }

    fn ncmp(&mut self, is_float: bool) -> Result<(), MachineException> {
        if is_float == true {
            let op1 = self.pop()?.to_float();
            let op2 = self.pop()?.to_float();
            if op1 == op2 {
                self.push(Data::Int(CMP_EQUAL))?;
            } else if op1 > op2 {
                self.push(Data::Int(CMP_GREATER_THAN))?;
            } else {
                self.push(Data::Int(CMP_LESS_THAN))?;
            }
            Ok(())
        } else {
            let op1 = self.pop()?.to_int();
            let op2 = self.pop()?.to_int();
            if op1 == op2 {
                self.push(Data::Int(CMP_EQUAL))?;
            } else if op1 > op2 {
                self.push(Data::Int(CMP_GREATER_THAN))?;
            } else {
                self.push(Data::Int(CMP_LESS_THAN))?;
            }
            Ok(())
        }
    }

    fn ccmp(&mut self) -> Result<(), MachineException> {
        let op1 = self.pop()?.to_char()?;
        let op2 = self.pop()?.to_char()?;
        if op1 == op2 {
            self.push(Data::Int(CMP_EQUAL))?;
        } else if op1 > op2 {
            self.push(Data::Int(CMP_GREATER_THAN))?;
        } else {
            self.push(Data::Int(CMP_LESS_THAN))?;
        }
        Ok(())
    }

    fn jmp(&mut self, jmp_type: Jmp, label: String) -> Result<bool, MachineException> {
        let address = *self
            .jmp_table
            .get(&label)
            .ok_or(MachineException::SegmentationFault)?;

        match jmp_type {
            Jmp::Unconditional => {
                if address < self.text_segment_end() {
                    self.pc = address;
                    Ok(true)
                } else {
                    Err(MachineException::SegmentationFault)
                }
            }
            Jmp::Equal => {
                let op1 = self.pop()?.to_int();
                if op1 == CMP_EQUAL {
                    if address < self.text_segment_end() {
                        self.pc = address;
                        Ok(true)
                    } else {
                        Err(MachineException::SegmentationFault)
                    }
                } else {
                    Ok(false)
                }
            }
            Jmp::NotEqual => {
                let op1 = self.pop()?.to_int();
                if op1 != CMP_EQUAL {
                    if address < self.text_segment_end() {
                        self.pc = address;
                        Ok(true)
                    } else {
                        Err(MachineException::SegmentationFault)
                    }
                } else {
                    Ok(false)
                }
            }
            Jmp::LessThan => {
                let op1 = self.pop()?.to_int();
                if op1 == CMP_LESS_THAN {
                    if address < self.text_segment_end() {
                        self.pc = address;
                        Ok(true)
                    } else {
                        Err(MachineException::SegmentationFault)
                    }
                } else {
                    Ok(false)
                }
            }
            Jmp::GreaterThan => {
                let op1 = self.pop()?.to_int();
                if op1 == CMP_GREATER_THAN {
                    if address < self.text_segment_end() {
                        self.pc = address;
                        Ok(true)
                    } else {
                        Err(MachineException::SegmentationFault)
                    }
                } else {
                    Ok(false)
                }
            }
            Jmp::LessThanEqual => {
                let op1 = self.pop()?.to_int();
                if op1 == CMP_EQUAL || op1 == CMP_LESS_THAN {
                    if address < self.text_segment_end() {
                        self.pc = address;
                        Ok(true)
                    } else {
                        Err(MachineException::SegmentationFault)
                    }
                } else {
                    Ok(false)
                }
            }
            Jmp::GreaterThanEqual => {
                let op1 = self.pop()?.to_int();
                if op1 == CMP_EQUAL || op1 == CMP_GREATER_THAN {
                    if address < self.text_segment_end() {
                        self.pc = address;
                        Ok(true)
                    } else {
                        Err(MachineException::SegmentationFault)
                    }
                } else {
                    Ok(false)
                }
            }
        }
    }

    fn heap_get(&self, address: usize) -> Result<Data, MachineException> {
        self.heap
            .get(address)
            .ok_or(MachineException::SegmentationFault)
            .cloned()
    }

    fn heap_put(&mut self, address: usize, data: Data) -> Result<(), MachineException> {
        let pointer = self
            .heap
            .get_mut(address as usize)
            .ok_or(MachineException::SegmentationFault)?;
        *pointer = data;
        Ok(())
    }

    fn load(&mut self, address: Data) -> Result<(), MachineException> {
        match address {
            Data::Int(address) => {
                let word = self.heap_get(address as usize)?;
                self.push(word)?;
                Ok(())
            }
            _ => Err(MachineException::MalformedOperand),
        }
    }

    fn store(&mut self, address: Data) -> Result<(), MachineException> {
        let word = self.pop()?;
        match address {
            Data::Int(address) => {
                self.heap_put(address as usize, word)?;
                Ok(())
            }
            _ => Err(MachineException::MalformedOperand),
        }
    }

    pub fn run(&mut self) -> Result<Option<Data>, MachineException> {
        let mut result: Option<Data> = None;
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
                MachineInstruction::Jmp(jmp_type, address) => {
                    let is_jmp_taken = self.jmp(jmp_type, address)?;
                    if is_jmp_taken == false {
                        self.pc += 1;
                    }
                    result = None;
                }
                MachineInstruction::Load(address) => match address {
                    Some(address) => {
                        self.load(address)?;
                        result = None;
                        self.pc += 1;
                    }
                    None => {
                        let address = self.pop()?;
                        self.load(address)?;
                        result = None;
                        self.pc += 1;
                    }
                },
                MachineInstruction::Store(address) => match address {
                    Some(address) => {
                        self.store(address)?;
                        result = None;
                        self.pc += 1;
                    }
                    None => {
                        let address = self.pop()?;
                        self.store(address)?;
                        result = None;
                        self.pc += 1;
                    }
                },
                MachineInstruction::Syscall(syscall) => match syscall.as_str() {
                    "lprint" => {
                        let lvalue = self.pop()?;
                        match lvalue {
                            Data::Int(value) => {
                                print!("{}", value);
                            }
                            Data::Float(value) => {
                                print!("{:?}", value);
                            }
                            Data::Char(value) => {
                                print!("{}", value);
                            }
                        }
                        result = None;
                        self.pc += 1;
                    }
                    "aprint" => {
                        let mut laddress = self.pop()?.to_int() as usize;
                        loop {
                            let character = self.heap_get(laddress)?.to_char()?;
                            if character == '\0' {
                                break;
                            } else {
                                print!("{}", character);
                                laddress += 1;
                            }
                        }
                        result = None;
                        self.pc += 1;
                    }
                    _ => {
                        return Err(MachineException::InvalidSyscall);
                    }
                },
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
    InvalidSyscall,
}

impl Debug for MachineException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StackUnderflow => write!(f, "Stack Underflow Exception"),
            Self::StackOverflow => write!(f, "Stack Overflow Exception"),
            Self::MalformedOperand => write!(f, "Malformed Operand Exception"),
            Self::Arithmetic => write!(f, "Arithmetic Exception"),
            Self::SegmentationFault => write!(f, "Segmentation Fault"),
            Self::InvalidSyscall => write!(f, "Invalid Syscall Exception"),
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
    Jmp(Jmp, String),
    Load(Option<Data>),
    Store(Option<Data>),
    Syscall(String),
}

#[derive(Clone)]
pub enum Data {
    Int(i64),
    Float(f64),
    Char(char),
}

impl Data {
    pub fn to_int(&self) -> i64 {
        match self {
            Self::Int(value) => *value,
            Self::Float(value) => *value as i64,
            Self::Char(value) => *value as i64,
        }
    }

    pub fn to_float(&self) -> f64 {
        match self {
            Self::Int(value) => *value as f64,
            Self::Float(value) => *value,
            Self::Char(value) => (*value as i64) as f64,
        }
    }

    pub fn to_char(&self) -> Result<char, MachineException> {
        match self {
            Self::Int(value) => {
                Ok(char::from_u32(*value as u32).ok_or(MachineException::MalformedOperand)?)
            }
            Self::Float(value) => {
                Ok(char::from_u32(*value as u32).ok_or(MachineException::MalformedOperand)?)
            }
            Self::Char(value) => Ok(*value),
        }
    }
}

impl Display for Data {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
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

#[derive(Clone)]
pub enum Jmp {
    Unconditional,
    Equal,
    NotEqual,
    LessThan,
    GreaterThan,
    LessThanEqual,
    GreaterThanEqual,
}
