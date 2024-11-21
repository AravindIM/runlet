use runlet::Machine;
use rustyline::{error::ReadlineError, DefaultEditor, Result};

fn main() -> Result<()> {
    let mut rl = DefaultEditor::new()?;
    println!("Welcome to Runlet!");
    loop {
        let readline = rl.readline(">> ");
        match readline {
            Ok(line) => {
                let input = line.as_str();
                rl.add_history_entry(input)?;
                let instruction = input.split_whitespace();
                if instruction.count() != 2 {
                    println!("ERROR: Malformed instruction - {}", line);
                } else {
                    println!("ERROR: Unknown instruction - {}", line);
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
