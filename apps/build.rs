pub const KERNEL_MEMORY_END: usize = 0x10_0000_0000;

fn main() {
    println!("cargo:rustc-link-arg=--image-base={:#x}", KERNEL_MEMORY_END);
}
