mod assembler;
mod interpreter;

use interpreter::run_interpreter;

fn main() {
    if let Err(e) = run_interpreter() {
        eprintln!("{:?}", e);
    }
}
