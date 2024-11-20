use rustyline::{error::ReadlineError, DefaultEditor, Result};

fn main() -> Result<()> {
    let mut rl = DefaultEditor::new()?;
    println!("Welcome to Runlet!");
    loop {
        let readline = rl.readline(">> ");
        match readline {
            Ok(line) => {
                rl.add_history_entry(line.as_str())?;
                println!("ERROR: Unknown instruction - {}", line);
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
