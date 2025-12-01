pub mod uart;

use spin::{Lazy, Mutex};
use uart::{UART0_ADDR, Uart};

static DEVICES: Lazy<Devices> = Lazy::new(|| {
    let uart0 = unsafe { Uart::new(UART0_ADDR) };
    Devices {
        uart0: Mutex::new(uart0),
    }
});

pub struct Devices {
    pub uart0: Mutex<Uart>,
}

pub fn get_devices() -> &'static Devices {
    &DEVICES
}
