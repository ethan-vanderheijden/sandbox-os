.balign 4
mtrap_entry:
    csrr sp, mscratch
    j machine_trap
