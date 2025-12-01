/*
 * The bottom 64 GiB of memory is always mapped one-to-one and contains the kernel along with
 * all memory-mapped devices. Userspace must make use of virtual memory above this range.
 */
pub const KERNEL_MEMORY_END: usize = 0x10_0000_0000;

/**
 * Generally, the ELF loader is free to place the stack wherever it wants. Since we are working with SV39
 * virtual memory, it must be within the 39-bit virtual address space (i.e. below 0x80_0000_0000).
 * We choose to leave the top 64 GiB of virtual address space open.
 */
pub(crate) const STACK_ADDRESS: usize = 0x70_0000_0000;

pub const PAGE_SIZE: usize = 4096;
