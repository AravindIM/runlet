mod instruction_table;
mod interpreter;
mod operation;
mod parser;

use interpreter::run_interpreter;

fn main() {
    if let Err(e) = run_interpreter() {
        eprintln!("{:?}", e);
    }
}
