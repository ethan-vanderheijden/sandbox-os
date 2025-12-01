use riscv::asm;
use riscv::register::satp;
use spin::Lazy;

use crate::{
    defs::KERNEL_MEMORY_END,
    vmem::{
        self, PAGE_SIZE, Page,
        errors::{self, VMemResult},
    },
};

const PTE_SIZE: usize = 8;
const SV39_HIGHEST_LEVEL: u8 = 2;

const MIN_MAPPABLE_VPN: usize = KERNEL_MEMORY_END / PAGE_SIZE;

// bottom 64 GiB terapage is mapped into every page table using gigapages
const GIGABYTE: usize = 0x4000_0000;
const NUM_KERNEL_PAGES: usize = KERNEL_MEMORY_END / GIGABYTE;
static KERNEL_MEMORY_MAP: Lazy<[PageTableEntry; NUM_KERNEL_PAGES]> = Lazy::new(|| {
    let mut memory_map = [PageTableEntry::new(); NUM_KERNEL_PAGES];
    for i in 0..(NUM_KERNEL_PAGES) {
        let ppn = i as u64 * (GIGABYTE as u64 / PAGE_SIZE as u64);
        memory_map[i] = memory_map[i]
            .set_ppn(ppn)
            .set_readable(true)
            .set_writable(true)
            .set_executable(true)
            .set_user_only(false)
            .set_global(true);
    }
    memory_map
});

fn get_pn_part(pn: usize, level: u8) -> usize {
    (pn >> (9 * level)) & 0x1FF
}

#[derive(Clone, Copy)]
pub struct PagePermission {
    pub readable: bool,
    pub writable: bool,
    pub executable: bool,
}

#[derive(Clone, Copy)]
struct PageTableEntry {
    bits: u64,
}

impl PageTableEntry {
    fn new() -> Self {
        // Mark as valid
        // mark as user only (public API should only be used for user space mappings)
        // mark dirty/access bits to avoid Svade instruction faults
        PageTableEntry {
            bits: 1 | (1 << 4) | (1 << 6) | (1 << 7),
        }
    }

    fn parse(bits: u64) -> Self {
        PageTableEntry { bits }
    }

    fn as_bytes(&self) -> [u8; 8] {
        self.bits.to_le_bytes()
    }

    fn set_single_bit(mut self, value: bool, shift: u64) -> Self {
        if value {
            self.bits |= 1 << shift;
        } else {
            self.bits &= !(1 << shift);
        }
        self
    }

    fn get_single_bit(&self, shift: u64) -> bool {
        (self.bits & (1 << shift)) != 0
    }

    fn is_valid(&self) -> bool {
        self.get_single_bit(0)
    }

    fn is_leaf(&self) -> bool {
        let readable = self.get_single_bit(1);
        let executable = self.get_single_bit(3);
        readable || executable
    }

    fn get_ppn(&self) -> u64 {
        (self.bits >> 10) & 0xFFF_FFFF_FFFF
    }

    fn set_ppn(mut self, ppn: u64) -> Self {
        // Physical page number is only 44 bits
        let ppn = ppn & 0xFFF_FFFF_FFFF;
        self.bits = (ppn << 10) | (self.bits & 0xFFC0_0000_0000_03FF);
        self
    }

    fn set_readable(self, readable: bool) -> Self {
        self.set_single_bit(readable, 1)
    }

    fn set_writable(self, writable: bool) -> Self {
        self.set_single_bit(writable, 2)
    }

    fn set_executable(self, executable: bool) -> Self {
        self.set_single_bit(executable, 3)
    }

    fn set_user_only(self, user_only: bool) -> Self {
        self.set_single_bit(user_only, 4)
    }

    fn set_global(self, global: bool) -> Self {
        self.set_single_bit(global, 5)
    }
}

impl From<PagePermission> for PageTableEntry {
    fn from(desc: PagePermission) -> Self {
        let mut pte = PageTableEntry::new();
        pte = pte.set_readable(desc.readable);
        pte = pte.set_writable(desc.writable);
        pte = pte.set_executable(desc.executable);
        pte
    }
}

pub struct SV39PageTable {
    root_page: Page,
    level: u8,
}

impl SV39PageTable {
    pub fn new() -> VMemResult<Self> {
        // Public API should never expose second level page tables
        let mut table = SV39PageTable::new_at_level(SV39_HIGHEST_LEVEL)?;
        for (i, entry) in KERNEL_MEMORY_MAP.iter().enumerate() {
            table.root_page.write(i * PTE_SIZE, &entry.as_bytes());
        }
        Ok(table)
    }

    pub fn canonicalize_addr(virt_addr: usize) -> usize {
        if (virt_addr >> 38) & 1 == 1 {
            virt_addr | 0xFFFF_FF80_0000_0000
        } else {
            virt_addr & 0x0000_007F_FFFF_FFFF
        }
    }

    fn new_at_level(level: u8) -> VMemResult<Self> {
        let mut root = vmem::alloc_page()?;
        root.zero();
        Ok(SV39PageTable {
            root_page: root,
            level: level,
        })
    }

    #[inline(always)]
    pub fn activate(&self) {
        unsafe {
            asm::sfence_vma_all();
            satp::set(satp::Mode::Sv39, 0, self.root_page.page_num as usize);
            asm::sfence_vma_all();
        }
    }

    fn get_entry(&self, index: usize) -> PageTableEntry {
        // page table entry is 8 bytes; gaurenteed to be valid
        let pte_data = self.root_page.read(index * PTE_SIZE, PTE_SIZE);
        PageTableEntry::parse(u64::from_le_bytes(pte_data.try_into().unwrap()))
    }

    pub fn translate(&self, virtual_addr: usize) -> Option<usize> {
        let vpn = virtual_addr >> 12;
        let pte = self.get_entry(get_pn_part(vpn, self.level));
        if pte.is_valid() {
            if pte.is_leaf() {
                let mut ppn = pte.get_ppn() as usize;
                for i in 0..self.level {
                    ppn &= !(0x1FF << (9 * i));
                    ppn |= get_pn_part(vpn, i) << (9 * i);
                }
                Some((ppn << 12) | (virtual_addr & 0xFFF))
            } else {
                let next_table = SV39PageTable {
                    root_page: Page {
                        page_num: pte.get_ppn() as usize,
                    },
                    level: self.level - 1,
                };
                next_table.translate(virtual_addr)
            }
        } else {
            None
        }
    }

    pub fn build_mapping(
        &mut self,
        virtual_page: usize,
        physical_page: usize,
        mapping: PagePermission,
    ) -> VMemResult<()> {
        if virtual_page < MIN_MAPPABLE_VPN {
            return Err(errors::Error::CantMapKernelMemory);
        }

        let index = get_pn_part(virtual_page, self.level);
        let pte = self.get_entry(index);
        if self.level == 0 {
            // create leaf entry, replacing any existing entry
            let new_pte = PageTableEntry::from(mapping).set_ppn(physical_page as u64);
            self.root_page.write(index * PTE_SIZE, &new_pte.as_bytes());
            Ok(())
        } else if pte.is_valid() && !pte.is_leaf() {
            let mut nested_table = SV39PageTable {
                root_page: Page {
                    page_num: pte.get_ppn() as usize,
                },
                level: self.level - 1,
            };
            nested_table.build_mapping(virtual_page, physical_page, mapping)
        } else {
            // create a second level page table
            // warning: we don't consider megapage entry
            let mut nested_table = SV39PageTable::new_at_level(self.level - 1)?;
            let new_pte = PageTableEntry::new().set_ppn(nested_table.root_page.page_num as u64);
            self.root_page.write(index * PTE_SIZE, &new_pte.as_bytes());
            match nested_table.build_mapping(virtual_page, physical_page, mapping) {
                Ok(_) => Ok(()),
                Err(e) => {
                    nested_table.free();
                    Err(e)
                }
            }
        }
    }

    pub fn free(self) {
        for i in 0..(PAGE_SIZE / PTE_SIZE) {
            let pte_data = self.get_entry(i);
            if pte_data.is_valid() {
                if pte_data.is_leaf() {
                    vmem::free_page(Page {
                        page_num: pte_data.get_ppn() as usize,
                    });
                } else {
                    let nested_table = SV39PageTable {
                        root_page: Page {
                            page_num: pte_data.get_ppn() as usize,
                        },
                        level: self.level - 1,
                    };
                    nested_table.free();
                }
            }
        }
        vmem::free_page(self.root_page);
    }
}

// most basic page table that only contains kernel memory mapping
static IDENTITY_MAP: Lazy<SV39PageTable> = Lazy::new(|| SV39PageTable::new().unwrap());

pub fn get_identity_map() -> &'static SV39PageTable {
    &IDENTITY_MAP
}
