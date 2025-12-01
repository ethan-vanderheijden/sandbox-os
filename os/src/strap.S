.balign 4
strap_entry:
    csrrw sp, sscratch, sp
    j supervisor_trap
