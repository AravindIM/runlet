use std::env;

use assembler::assemble_file;
use runlet::Machine;

mod assembler;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut machine = Machine::new();
    match args.get(1) {
        Some(path) => {
            let assembler_output = assemble_file(path);
            match assembler_output {
                Ok(assembler_output) => {
                    machine.append_to_jmp_table(assembler_output.jmp_table);
                    machine.append_to_text(assembler_output.instructions);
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
