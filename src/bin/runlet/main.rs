use std::env;

use assembler::assemble_file;
use runlet::Machine;

mod assembler;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut machine = Machine::new();
    match args.get(1) {
        Some(path) => {
            let instructions = assemble_file(path);
            match instructions {
                Ok(instructions) => {
                    machine.append_to_text(instructions);
                    if let Err(e) = machine.run() {
                        eprintln!("ERROR: {:?}", e);
                    }
                }
                Err(e) => {
                    eprintln!("ERROR: {:?}", e);
                }
            }
        }
        None => {
            eprintln!("ERROR: Please provide the path to the file to be assembled");
        }
    }
}
