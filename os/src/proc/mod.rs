pub mod errors;

extern crate alloc;

use alloc::{string::String, vec::Vec};
use core::arch::asm;
use elf::{
    abi::{EI_NIDENT, EM_RISCV, ET_EXEC, PF_R, PF_W, PF_X, PT_DYNAMIC, PT_INTERP, PT_LOAD},
    endian::LittleEndian,
    file::{self, Class, FileHeader},
    segment::SegmentTable,
};
use log::info;
use riscv::register::{sepc, sstatus};

use crate::{
    defs::{PAGE_SIZE, STACK_ADDRESS},
    fs::io::ReaderRef,
    proc::errors::{
        DynamicLinkingNotSupported, InvalidStructure, NotElf64, NotExecutable, NotRiscv, ProcResult,
    },
    vmem::{
        self, Page,
        page_table::{PagePermission, SV39PageTable},
    },
};

const ELF64_HEADER_SIZE: usize = 64;

#[repr(C)]
struct Registers {
    ra: u64,
    sp: u64,
    gp: u64,
    tp: u64,
    t: [u64; 7],
    s: [u64; 12],
    a: [u64; 8],
}

impl Registers {
    fn new() -> Self {
        Registers {
            ra: 0,
            sp: 0,
            gp: 0,
            tp: 0,
            t: [0; 7],
            s: [0; 12],
            a: [0; 8],
        }
    }

    #[inline(always)]
    unsafe fn load(&self) {
        unsafe {
            asm!("ld ra, 0(a7)",
                "ld sp, 8(a7)",
                "ld gp, 16(a7)",
                "ld tp, 24(a7)",
                "ld t0, 32(a7)",
                "ld t1, 40(a7)",
                "ld t2, 48(a7)",
                "ld t3, 56(a7)",
                "ld t4, 64(a7)",
                "ld t5, 72(a7)",
                "ld t6, 80(a7)",
                "ld s0, 88(a7)",
                "ld s1, 96(a7)",
                "ld s2, 104(a7)",
                "ld s3, 112(a7)",
                "ld s4, 120(a7)",
                "ld s5, 128(a7)",
                "ld s6, 136(a7)",
                "ld s7, 144(a7)",
                "ld s8, 152(a7)",
                "ld s9, 160(a7)",
                "ld s10, 168(a7)",
                "ld s11, 176(a7)",
                "ld a0, 184(a7)",
                "ld a1, 192(a7)",
                "ld a2, 200(a7)",
                "ld a3, 208(a7)",
                "ld a4, 216(a7)",
                "ld a5, 224(a7)",
                "ld a6, 232(a7)",
                // make sure to laod a7 last since it's used as base pointer
                "ld a7, 240(a7)",
                in("a7") self as *const Registers as u64,
                options(nostack)
            );
        }
    }
}

pub struct Proc {
    pid: usize,
    pages: Vec<Page>,
    page_table: SV39PageTable,
    pc: usize,
    saved_registers: Registers,
}

impl Proc {
    pub fn switch_to(&self) -> ! {
        self.page_table.activate();
        unsafe {
            sepc::write(self.pc);
            sstatus::set_spp(sstatus::SPP::User);
            self.saved_registers.load();
            asm!("sret", options(noreturn));
        }
    }
}

pub fn load_elf(elf_reader: &mut impl ReaderRef) -> ProcResult<Proc> {
    let header_bytes = elf_reader.read_exact_ref(0, ELF64_HEADER_SIZE)?;
    let ident = file::parse_ident::<LittleEndian>(header_bytes)?;
    let header_bytes = &header_bytes[EI_NIDENT..];
    let header = FileHeader::parse_tail(ident, header_bytes)?;

    if header.e_type != ET_EXEC {
        return Err(errors::Error::NotExecutable(NotExecutable {
            e_type: header.e_type,
        }));
    }
    if header.e_machine != EM_RISCV {
        return Err(errors::Error::NotRiscv(NotRiscv {
            machine: header.e_machine,
        }));
    }

    let (endian, class, _, _) = ident;
    if !matches!(class, Class::ELF64) {
        return Err(errors::Error::NotElf64(NotElf64));
    }

    let prog_header_bytes = elf_reader.read_exact_ref(
        header.e_phoff as usize,
        (header.e_phnum * header.e_phentsize) as usize,
    )?;
    let prog_headers = SegmentTable::new(endian, class, prog_header_bytes);
    let mut load_segments = Vec::new();
    let mut total_pages = 1; // reserve one page for stack

    for prog_header in prog_headers {
        if prog_header.p_type == PT_DYNAMIC || prog_header.p_type == PT_INTERP {
            return Err(errors::Error::DynamicLinkingNotSupported(
                DynamicLinkingNotSupported,
            ));
        }

        if prog_header.p_type == PT_LOAD {
            if prog_header.p_memsz < prog_header.p_filesz {
                return Err(errors::Error::InvalidStructure(InvalidStructure(
                    String::from(
                        "For each loadable segment, p_memsz must be at least as large as p_filesz.",
                    ),
                )));
            }
            load_segments.push(prog_header);
            total_pages += vmem::bytes_to_pages(prog_header.p_memsz as usize);
        }
    }

    let mut pages = vmem::alloc_pages(total_pages)?;
    let mut page_index = 0;

    let mut page_table = SV39PageTable::new()?;

    let stack_page = (STACK_ADDRESS / PAGE_SIZE) - 1;
    page_table.build_mapping(
        stack_page,
        pages[page_index].num(),
        PagePermission {
            readable: true,
            writable: true,
            executable: false,
        },
    )?;
    page_index += 1;

    info!(
        "Translasted address: {0:#x}",
        page_table.translate(STACK_ADDRESS - 1).unwrap()
    );

    for segment in load_segments {
        let data =
            elf_reader.read_exact_ref(segment.p_offset as usize, segment.p_filesz as usize)?;

        let mapping_desc = PagePermission {
            readable: (segment.p_flags & PF_R) != 0,
            writable: (segment.p_flags & PF_W) != 0,
            executable: (segment.p_flags & PF_X) != 0,
        };

        let mut v_offset_page = segment.p_vaddr as usize / PAGE_SIZE;
        let v_offset_in_page = segment.p_vaddr as usize % PAGE_SIZE;
        page_table.build_mapping(v_offset_page, pages[page_index].num(), mapping_desc)?;
        v_offset_page += 1;

        let mut offset = pages[page_index].write(v_offset_in_page, data);
        page_index += 1;

        while offset < data.len() {
            page_table.build_mapping(v_offset_page, pages[page_index].num(), mapping_desc)?;
            v_offset_page += 1;

            offset += pages[page_index].write(0, &data[offset..]);
            page_index += 1;
        }
    }

    let mut registers = Registers::new();
    registers.sp = SV39PageTable::canonicalize_addr(STACK_ADDRESS) as u64;
    Ok(Proc {
        pid: 0,
        pages,
        page_table,
        pc: SV39PageTable::canonicalize_addr(header.e_entry as usize),
        saved_registers: registers,
    })
}
