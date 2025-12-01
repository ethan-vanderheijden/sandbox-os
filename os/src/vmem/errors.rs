use core::fmt::Display;

#[derive(Debug, Clone)]
pub struct OutOfPages {
    pub needed: usize,
    pub available: usize,
}

impl Display for OutOfPages {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_fmt(format_args!(
            "Needed {} pages but only {} remain.",
            self.needed, self.available
        ))
    }
}

#[derive(Debug)]
pub enum Error {
    OutOfPages(OutOfPages),
    CantMapKernelMemory,
}

impl Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Error::OutOfPages(err) => err.fmt(f),
            Error::CantMapKernelMemory => f.write_str("Cannot map pages inside kernel memory."),
        }
    }
}

pub type VMemResult<T> = Result<T, Error>;
