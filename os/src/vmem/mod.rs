pub mod errors;
pub mod page_table;

extern crate alloc;

use alloc::vec::Vec;
use bit_vec::BitVec;
use core::{cmp::min, slice};
use spin::{Mutex, Once};

use crate::{defs::PAGE_SIZE, vmem::errors::{OutOfPages, VMemResult}};

static PAGES: spin::Once<PagesCollection> = Once::new();

struct PagesCollection {
    first_page: usize,
    last_page: usize,
    pages_used: Mutex<PagesUsed>,
}

fn get_page_collection() -> &'static PagesCollection {
    PAGES.get().expect("Virtual memory was never initialized.")
}

struct PagesUsed {
    used: BitVec,
    last_free: usize,
}

pub struct Page {
    page_num: usize,
}

impl Page {
    pub fn write(&mut self, start: usize, data: &[u8]) -> usize {
        if start < PAGE_SIZE {
            let to_write = min(data.len(), PAGE_SIZE - start);
            let addr = (self.page_num * PAGE_SIZE + start) as *mut u8;
            unsafe {
                addr.copy_from(data.as_ptr(), to_write);
            }
            to_write
        } else {
            0
        }
    }

    pub fn read(&self, start: usize, len: usize) -> &[u8] {
        if start < PAGE_SIZE {
            let len = min(len, PAGE_SIZE - start);
            let addr = (self.page_num * PAGE_SIZE + start) as *const u8;
            unsafe { slice::from_raw_parts(addr, len) }
        } else {
            &[]
        }
    }

    pub fn zero(&mut self) {
        let addr = (self.page_num * PAGE_SIZE) as *mut u8;
        unsafe {
            addr.write_bytes(0, PAGE_SIZE);
        }
    }

    pub fn num(&self) -> usize {
        self.page_num
    }

    pub fn addr(&self) -> usize {
        self.page_num * PAGE_SIZE
    }
}

fn find_free_pages(to_fill: &mut [Page]) -> VMemResult<()> {
    let page_collection = get_page_collection();
    let mut pages = page_collection.pages_used.lock();
    let mut fill_index = 0;
    let last_free_index = pages.last_free - page_collection.first_page;
    for i in (last_free_index..pages.used.len()).chain(0..last_free_index) {
        if fill_index == to_fill.len() {
            break;
        }

        if !pages.used.get(i).unwrap() {
            to_fill[fill_index] = Page {
                page_num: i + page_collection.first_page,
            };
            fill_index += 1;
        }
    }

    if fill_index == to_fill.len() {
        pages.last_free = to_fill.last().unwrap().page_num + 1;
        if pages.last_free > page_collection.last_page {
            pages.last_free = page_collection.first_page;
        }

        for page in to_fill {
            pages
                .used
                .set(page.page_num - page_collection.first_page, true);
        }
        Ok(())
    } else {
        Err(errors::Error::OutOfPages(OutOfPages {
            needed: to_fill.len(),
            available: fill_index,
        }))
    }
}

pub fn alloc_page() -> VMemResult<Page> {
    let mut page = [Page { page_num: 0 }];
    find_free_pages(&mut page)?;
    Ok(page.into_iter().next().unwrap())
}

pub fn alloc_pages(count: u32) -> VMemResult<Vec<Page>> {
    if count == 0 {
        return Ok(Vec::new());
    }
    let mut alloced = Vec::with_capacity(count as usize);
    alloced.resize_with(count as usize, || Page { page_num: 0 });
    find_free_pages(&mut alloced)?;
    Ok(alloced)
}

pub fn free_page(page: Page) {
    let page_collection = get_page_collection();
    let mut pages = page_collection.pages_used.lock();
    pages
        .used
        .set(page.page_num - page_collection.first_page, false);
}

pub fn bytes_to_pages(bytes: usize) -> u32 {
    ((bytes + PAGE_SIZE - 1) / PAGE_SIZE) as u32
}

pub fn initialize(free_start: usize, free_end: usize) {
    PAGES.call_once(|| {
        // round up free_start to nearest page
        let start_page = (free_start + PAGE_SIZE - 1) / PAGE_SIZE;
        // round down free_end to nearest page
        let end_page = free_end / PAGE_SIZE;
        let bitmap = BitVec::from_elem(end_page - start_page + 1, false);
        PagesCollection {
            first_page: start_page,
            last_page: end_page,
            pages_used: Mutex::new(PagesUsed {
                used: bitmap,
                last_free: start_page,
            }),
        }
    });
}
