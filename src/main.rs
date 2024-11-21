use runlet::Machine;
use rustyline::{error::ReadlineError, DefaultEditor};

fn main() -> rustyline::Result<()> {
    let mut machine = Machine::new();
    let mut rl = DefaultEditor::new()?;
    println!("Welcome to Runlet!");
    loop {
        let readline = rl.readline(">> ");
        match readline {
            Ok(line) => {
                let input = line.as_str();
                rl.add_history_entry(input)?;
                let instruction: Vec<String> = input
                    .split_whitespace()
                    .map(|word| word.to_string())
                    .collect();
                if instruction.len() != 2 {
                    println!("ERROR: Malformed instruction - {}", line);
                } else {
                    let operation = instruction.get(0).unwrap().to_lowercase();
                    let operand = instruction.get(1).unwrap().to_string();
                    if operation == "push" {
                        machine.push(operand);
                        dbg!(&machine);
                    } else {
                        println!("ERROR: Unknown instruction - {}", operation);
                    }
                }
            }
            Err(ReadlineError::Interrupted) => {
                println!("ERROR: Keyboard Interrupt!");
                break;
            }
            Err(ReadlineError::Eof) => {
                println!("Bye!");
                break;
            }
            Err(err) => {
                println!("ERROR: {:?}", err);
                break;
            }
        }
    }
    Ok(())
}
