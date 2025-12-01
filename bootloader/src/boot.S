.section .text.boot
.global boot

boot:
    csrr t0, mhartid
    li t1, 1
    bne t0, t1, spin

    .option push
    .option norelax
    la gp, __global_pointer$
    .option pop

    la sp, _stack_top

    la t0, _bss_start
    la t1, _bss_end
clear_bss:
    bgeu t0, t1, clearing_done
    sb zero, 0(t0)
    addi t0, t0, 1
    j clear_bss
clearing_done:

    la a0, _heap_start
    la a1, _heap_end
    la a2, _free_mem_start
    la a3, free_mem_end_data
    ld a3, 0(a3)
    call entry
spin:
    wfi
    j spin
.align 3
free_mem_end_data:
    .dword _free_mem_end
