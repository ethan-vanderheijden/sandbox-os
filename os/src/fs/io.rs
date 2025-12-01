use crate::fs::errors::{Error, IOResult, OutOfData};

pub trait ReaderRef {
    fn read_exact_ref(&mut self, start: usize, len: usize) -> IOResult<&[u8]>;
}

pub trait Reader: ReaderRef {
    fn read_exact(&mut self, start: usize, buf: &mut [u8]) -> IOResult<()>;
}

impl ReaderRef for &[u8] {
    fn read_exact_ref(&mut self, start: usize, len: usize) -> IOResult<&[u8]> {
        if start + len > self.len() {
            let available = if start < self.len() {
                self.len() - start
            } else {
                0
            };
            Err(Error::OutOfData(OutOfData {
                available,
                needed: len,
            }))
        } else {
            Ok(&self[start..start + len])
        }
    }
}

impl Reader for &[u8] {
    fn read_exact(&mut self, start: usize, buf: &mut [u8]) -> IOResult<()> {
        let data_ref = self.read_exact_ref(start, buf.len())?;
        buf.copy_from_slice(data_ref);
        Ok(())
    }
}
