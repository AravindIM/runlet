# Runlet

## Test and Deploy
Use the built-in continuous integration in GitLab.

## Usage
```
cargo run
```

## Support
Contact me at: aravindim@yahoo.com

## Roadmap
- [x] Assemble File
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
    - [ ] syscall
        - [x] lprint syscall
        - [ ] aprint syscall
        - [ ] linput syscall
        - [ ] ainput syscall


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
