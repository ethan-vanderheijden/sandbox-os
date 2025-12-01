#![no_std]
#![no_main]

use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[macro_export]
macro_rules! entrypoint {
    ( $entry:ident ) => {
        #[unsafe(no_mangle)]
        pub fn _start() {
            $entry();
        }
    };
}
