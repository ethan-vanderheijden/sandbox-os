use core::fmt::Display;

#[derive(Debug, Clone)]
pub struct OutOfData {
    pub available: usize,
    pub needed: usize,
}

impl Display for OutOfData {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_fmt(format_args!(
            "Needed {} bytes. Found {} bytes.",
            self.needed, self.available
        ))
    }
}

#[derive(Debug)]
pub enum Error {
    OutOfData(OutOfData),
}

impl Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Error::OutOfData(err) => err.fmt(f),
        }
    }
}

pub type IOResult<T> = Result<T, Error>;
