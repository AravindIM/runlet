loop:
aload 0
push 1
iadd
astore 0
aload 0
syscall lprint
push '\n'
syscall lprint
push 10
aload 0
icmp
jl loop
