#![no_std]

pub mod defs;
pub mod devices;
pub mod fs;
pub mod proc;
pub mod vmem;

mod logging;

extern crate alloc;

use alloc::{boxed::Box, string::String, vec::Vec};
use core::{arch::global_asm, fmt::Write, slice};
use log::{LevelFilter, info, set_logger, set_max_level};
use riscv::register::{
    scause, sscratch, stval,
    stvec::{self, Stvec},
};

use crate::{defs::PAGE_SIZE, logging::UartLogger};

global_asm!(include_str!("strap.S"));

unsafe extern "C" {
    fn strap_entry();
}

#[unsafe(no_mangle)]
fn supervisor_trap() -> ! {
    panic!(
        "Supervisor trap with: scause = {:#x}, stval = {:#x}",
        scause::read().bits(),
        stval::read()
    );
}

pub fn kmain() -> ! {
    let log_level = LevelFilter::Debug;
    set_max_level(LevelFilter::Debug);

    let devices = devices::get_devices();
    let uart_logger = Box::new(UartLogger::new(&devices.uart0, log_level));
    set_logger(Box::leak(uart_logger)).unwrap();

    let page = vmem::alloc_page().expect("Failed to allocate stack page for supervisor trap.");
    unsafe {
        sscratch::write(page.addr() + PAGE_SIZE);

        let mut stvec_value = Stvec::from_bits(0);
        stvec_value.set_address(strap_entry as usize);
        stvec_value.set_trap_mode(stvec::TrapMode::Direct);
        stvec::write(stvec_value);
    }

    info!("Testing print...");

    let mut shell = unsafe { slice::from_raw_parts(0xc0000000 as *const u8, 7000) };
    for i in 0..100 {
        info!("shell[{}] = {:#x}", i, shell[i]);
    }
    let shell_proc = proc::load_elf(&mut shell).expect("Failed to load shell process");

    let mut uart0 = devices.uart0.lock();
    uart0.write_str("Enter 5 characters:\n").unwrap();
    let mut input = Vec::new();
    for _ in 1..=5 {
        input.push(uart0.read_byte());
    }
    uart0
        .write_fmt(format_args!(
            "You entered '{}'",
            String::from_utf8(input).unwrap()
        ))
        .unwrap();

    shell_proc.switch_to();
}
