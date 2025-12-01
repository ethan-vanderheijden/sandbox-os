set confirm off
set architecture riscv:rv64
target extended-remote :3333

add-symbol-file build/bootloader

set disassemble-next-line auto
set riscv use-compressed-breakpoints no

hbreak *0x40000004
jump *0x40000000
del 1
