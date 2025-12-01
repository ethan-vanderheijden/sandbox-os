#![no_std]
#![no_main]

use buddy_system_allocator::LockedHeap;
use os::defs::PAGE_SIZE;
use core::arch::asm;
use core::fmt::Write;
use core::{arch::global_asm, panic::PanicInfo};
use os::devices::uart::{UART0_ADDR, Uart};
use os::vmem::{self, page_table};
use riscv::asm;
use riscv::register::medeleg::Medeleg;
use riscv::register::mideleg::Mideleg;
use riscv::register::mtvec::Mtvec;
use riscv::register::{
    mcause, medeleg, mepc, mideleg, mie, mscratch, mstatus, mtval, mtvec, pmpaddr0, pmpcfg0,
};

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    unsafe {
        // create a new Uart instance (don't use logging facilities) to avoid potential deadlock
        let mut uart0 = Uart::new(UART0_ADDR);
        writeln!(uart0, "PANIC: {}", info).unwrap();
    }
    loop {
        asm::wfi();
    }
}

global_asm!(include_str!("boot.S"));
global_asm!(include_str!("mtrap.S"));

unsafe extern "C" {
    fn mtrap_entry();
}

#[global_allocator]
static HEAP_ALLOCATOR: LockedHeap<33> = LockedHeap::<33>::empty();

#[unsafe(no_mangle)]
pub fn entry(heap_start: usize, heap_end: usize, free_mem_start: usize, free_mem_end: usize) -> ! {
    unsafe {
        HEAP_ALLOCATOR
            .lock()
            .init(heap_start, heap_end - heap_start);
    }

    machine_mode_setup(free_mem_start, free_mem_end);
}

#[unsafe(no_mangle)]
fn machine_trap() -> ! {
    panic!(
        "Machine mode trap occurred:\nmcause = {:#x}, mtval = {:#x}",
        mcause::read().bits(),
        mtval::read()
    );
}

fn machine_mode_setup(free_mem_start: usize, free_mem_end: usize) -> ! {
    unsafe {
        let mut mtvec_value = Mtvec::from_bits(0);
        mtvec_value.set_address(mtrap_entry as usize);
        mtvec_value.set_trap_mode(mtvec::TrapMode::Direct);
        mtvec::write(mtvec_value);
    }

    vmem::initialize(free_mem_start, free_mem_end);
    let page =
        vmem::alloc_page().expect("Failed to allocate stack page for machine mode trap handler.");
    unsafe {
        // mtrap_entry will use this as the top of the stack
        mscratch::write(page.addr() + PAGE_SIZE);
    }

    let identity_map = page_table::get_identity_map();
    identity_map.activate();

    unsafe {
        // pmp disables all access by default; must give supervisor access to all memory
        pmpaddr0::write(!0);
        pmpcfg0::write(0xf);

        // disable all interrupts/exceptions in machine mode so we can handle
        // them in supervisor mode
        mie::clear_mext();
        mie::clear_mtimer();
        mie::set_msoft();
        mie::set_sext();
        mie::set_stimer();
        mie::set_ssoft();
        mstatus::set_mpie();

        medeleg::write(Medeleg::from_bits(!0));
        mideleg::write(Mideleg::from_bits(!0));

        mepc::write(os::kmain as usize);
        mstatus::set_mpp(mstatus::MPP::Supervisor);

        asm!("mv a0, {}", in(reg) free_mem_start);
        asm!("mv a1, {}", in(reg) free_mem_end);
        asm!("mret", options(noreturn));
    }
}
