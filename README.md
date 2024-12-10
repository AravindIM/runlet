# Runlet

## Usage

1. Install Rust: https://www.rust-lang.org/tools/install
2. Git clone the repo
```sh
git clone https://gitlab.com/AravindIM/runlet
```
3. Cd into the directory
```sh
cd runlet
```
4. Create a file containing the IR Code
5. Run the file
```sh
cargo run -- <file-path>
```
eg:
```sh
cargo run -- ./test.asm
```

## Support
Contact me at: aravindim@yahoo.com

## Roadmap
- [x] Assembler for assembling file
- [ ] Instruction Set
    - [x] push instruction
    - [x] pop instruction
    - [x] math instructions
        - [x] iadd instructions
        - [x] isub instructions
        - [x] imul instructions
        - [x] idiv instructions
        - [x] imod instructions
        - [x] fadd instructions
        - [x] fsub instructions
        - [x] fmul instructions
        - [x] fdiv instructions
    - [ ] logical operation instructions
        - [ ] and instruction
        - [ ] or instruction
        - [ ] not instruction
    - [x] load instructions
        - [x] lload instruction
        - [x] aload instruction
    - [x] store instructions
        - [x] lstore instruction
        - [x] astore instruction
    - [x] cmp instruction
        - [x] icmp instructions
        - [x] fcmp instructions
        - [x] ccmp instructions
    - [x] jmp instructions
        - [x] jmp table
        - [x] unconditional jmp instruction (jmp)
        - [x] conditional jmp instuctions
            - [x] je instruction
            - [x] jne instruction
            - [x] jl instruction
            - [x] jg instruction
            - [x] jle instruction
            - [x] jge instruction
    - [ ] function call instructions
        - [ ] call instruction
        - [ ] ret instruction
    - [ ] heap allocation instructions
    - [ ] syscall
        - [x] lprint syscall
        - [x] aprint syscall
        - [ ] linput syscall
        - [ ] ainput syscall


## Instuction Set

### Labels

Labels can only contain alphabets, numbers and underscores and it must start with either a character or an underscore:
```asm
label_name1:
```

### Push

1. Push an integer to stack
```asm
push 42
```
2. Push a float point number to stack
```asm
push 3.14
```
3. Push a character to stack
```asm
push 'a'
```

### Pop

1. Pop a value from stack
```asm
pop
```

### Mathematical Operations

Runlet will try to convert the values based on the datatype of the operation performed

1. Integer addition of values from stack in the order they were popped from it
```asm
iadd
```
2. Integer subtaction of values from stack in the order they were popped from it
```asm
isub
```
3. Integer multiplication of values from stack in the order they were popped from it
```asm
imul
```
4. Integer division of values from stack in the order they were popped from it
```asm
idiv
```
5. Integer modulus operation of values from stack in the order they were popped from it
```asm
imod
```
6. Floating point addition of values from stack in the order they were popped from it
```asm
fadd
```
7. Floating point subtaction of values from stack in the order they were popped from it
```asm
fsub
```
8. Floating point multiplication of values from stack in the order they were popped from it
```asm
fmul
```
9. Floating point division of values from stack in the order they were popped from it
```asm
fdiv
```

### Comparison Operators

Runlet stores back the result of comparison back to stack which is 0 if equal, -1 if less than, and 1 if equal

1. Integer comparison of values from stack in the order they were popped from it
```asm
icmp
```
2. Floating point comparison of values from stack in the order they were popped from it
```asm
fcmp
```
3. Character comparison of values from stack in the order they were popped from it
```asm
ccmp
```

### Jump Instructions

Runlet pops the value from stack as input for jump operation (except unconditional jump) and considers 0 as equal, -1 as less than and 1 as greater than

1. Unconditional jump
```asm
jmp
```
2. Jump if equal
```asm
je
```
3. Jump if not equal
```asm
jne
```
4. Jump if less than
```asm
jl
```
5. Jump if greater than
```asm
jl
```
6. Jump if less than or equal to
```asm
jle
```
7. Jump if greater than or equal to
```asm
jge
```

### Load and Store Instructions

Load value onto stack or store them on heap from stack

Runlet pops the value from stack as input address for local load and local store instruction

1. Local load (Load from address on stack)
```asm
lload
```
2. Local store (Load from address on stack)
```asm
lstore
```
3. Load value to stack from address
```asm
aload <address>
```
eg:
```asm
aload 2
```
4. Store value on stack to address
```asm
astore <address>
```
eg:
```asm
astore 2
```

### System Calls

Runlet pops the value from stack as input address for address print

System calls follow the format of
```asm
syscall <syscall-name>
```

1. Print value on stack while converting them to string
```asm
syscall lprint
```
2. Print value on heap pointed by the address on stack
```asm
syscall aprint
```


## Contributing
- Open to contributions
- Fork this repo and send merge requests
- Please make sure your commits follow conventional commit messages: https://www.conventionalcommits.org/en/v1.0.0/
- Use rust-analyzer for lsp


## Authors and acknowledgment
Currently authored by Aravind I M

## License
Licensed under GPL-3.0

## Project status
Currently undergoing active development
