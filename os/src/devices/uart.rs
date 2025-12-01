use core::fmt::Write;
use bitflags::bitflags;

#[repr(C, align(4))]
struct Registers {
    rbr_thr: u8,
    _unused1: [u32; 4],
    lsr: LsrFlags,
    _unused2: [u32; 58],
}

bitflags! {
    #[repr(transparent)]
    #[derive(Copy, Clone, Debug, Eq, PartialEq)]
    struct LsrFlags: u8 {
        const RFE  = 1 << 7;
        const TEMT = 1 << 6;
        const THRE = 1 << 5;
        const BI   = 1 << 4;
        const FE   = 1 << 3;
        const PE   = 1 << 2;
        const OE   = 1 << 1;
        const DR   = 1 << 0;
    }
}

pub const UART0_ADDR: usize = 0x1000_0000;

pub struct Uart {
    registers: *mut Registers,
}

unsafe impl Send for Uart {}

impl Uart {
    pub unsafe fn new(base_address: usize) -> Self {
        Uart {
            registers: base_address as *mut Registers,
        }
    }

    pub fn write_byte(&mut self, byte: u8) {
        if byte == b'\n' {
            self.write_byte(b'\r');
        }

        while !self.read_lsr().contains(LsrFlags::THRE) {}
        unsafe {
            (*self.registers).rbr_thr = byte;
        }
    }

    pub fn read_byte(&mut self) -> u8 {
        while !self.read_lsr().contains(LsrFlags::DR) {}
        unsafe { (*self.registers).rbr_thr }
    }

    fn read_lsr(&self) -> LsrFlags {
        unsafe { (*self.registers).lsr }
    }
}

impl Write for Uart {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for byte in s.as_bytes() {
            self.write_byte(*byte);
        }
        Ok(())
    }
}
