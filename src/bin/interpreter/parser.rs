use runlet::MachineException;

pub fn parse_string(raw_string: &str) -> Result<String, MachineException> {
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
