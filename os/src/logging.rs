use core::fmt::Write;
use log::{LevelFilter, Log};
use spin::Mutex;

use crate::devices::uart::Uart;

pub struct UartLogger<'a> {
    uart: &'a Mutex<Uart>,
    filter: LevelFilter,
}

impl<'a> UartLogger<'a> {
    pub fn new(uart: &Mutex<Uart>, filter: LevelFilter) -> UartLogger {
        UartLogger { uart: uart, filter }
    }
}

impl<'a> Log for UartLogger<'a> {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() <= self.filter
    }

    fn log(&self, record: &log::Record) {
        if self.enabled(record.metadata()) {
            let mut uart = self.uart.lock();
            writeln!(
                uart,
                "{}:{} -- {}",
                record.level(),
                record.target(),
                record.args()
            )
            .unwrap();
        }
    }

    fn flush(&self) {}
}
