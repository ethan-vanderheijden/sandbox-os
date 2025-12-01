OUTPUT_FORMAT("elf64-littleriscv")
OUTPUT_ARCH("riscv")

ENTRY(boot)

MEMORY
{
    OS_MEM (rwx) : ORIGIN = 0x40000000, LENGTH = 128M
    FREE_MEM (rwx) : ORIGIN = ORIGIN(OS_MEM) + LENGTH(OS_MEM), LENGTH = 0x100000000 - LENGTH(OS_MEM)
}

SECTIONS
{
    .text : {
        *(.text.boot)
        *(.text)
        . = ALIGN(8);
    } > OS_MEM

    .rodata : {
        . = ALIGN(8);
        _global_pointer = . + 0x800;
        *(.rodata)
        *(.srodata*)
        . = ALIGN(8);
    } > OS_MEM

    .data : { 
        . = ALIGN(8);
        *(.sdata*)
        *(.data*)
        . = ALIGN(8);
    } > OS_MEM

    .bss : {
        . = ALIGN(8);
        _bss_start = .;
        *(.sbss*)
        *(.bss*)
        *(COMMON)
        . = ALIGN(8);
        _bss_end = .;
    } > OS_MEM

    . = ALIGN(8);
    _heap_start = .;

    _stack_size = 64K;
    _stack_top = ORIGIN(OS_MEM) + LENGTH(OS_MEM);
    _heap_end = _stack_top - _stack_size;

    _free_mem_start = ORIGIN(FREE_MEM);
    _free_mem_end = ORIGIN(FREE_MEM) + LENGTH(FREE_MEM);

    ASSERT(_heap_start <= _heap_end, "Error: Heap collides with stack")
    ASSERT(_heap_end - _heap_start >= 256K, "Error: Heap is not at least 256K big.")
    ASSERT(_free_mem_end == 0x140000000, "Calculations are wrong")
    ASSERT(_free_mem_end - _free_mem_start >= 256K, "Error: Free memory region is not at least 256K big.")
}
