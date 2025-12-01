extern crate alloc;

use alloc::string::String;
use core::fmt::Display;
use elf::ParseError;

use crate::{fs, vmem};

#[derive(Debug, Clone)]
pub struct NotElf64;

impl Display for NotElf64 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("Executable is not a 64-bit ELF.")
    }
}

#[derive(Debug, Clone)]
pub struct NotExecutable {
    pub e_type: u16,
}

impl Display for NotExecutable {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_fmt(format_args!(
            "ELF type is {} but needs to be an executable.",
            self.e_type
        ))
    }
}

#[derive(Debug, Clone)]
pub struct NotRiscv {
    pub machine: u16,
}

impl Display for NotRiscv {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_fmt(format_args!(
            "ELF machine type is {} but needs to be RISC-V.",
            self.machine
        ))
    }
}

#[derive(Debug, Clone)]
pub struct DynamicLinkingNotSupported;

impl Display for DynamicLinkingNotSupported {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("Dynamically linked executables are not supported.")
    }
}

#[derive(Debug, Clone)]
pub struct InvalidStructure(pub String);

impl Display for InvalidStructure {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug)]
pub enum Error {
    ElfError(ParseError),
    IOError(fs::errors::Error),
    VMemError(vmem::errors::Error),
    NotElf64(NotElf64),
    NotExecutable(NotExecutable),
    NotRiscv(NotRiscv),
    DynamicLinkingNotSupported(DynamicLinkingNotSupported),
    InvalidStructure(InvalidStructure),
}

impl From<ParseError> for Error {
    fn from(value: ParseError) -> Self {
        Error::ElfError(value)
    }
}

impl From<fs::errors::Error> for Error {
    fn from(value: fs::errors::Error) -> Self {
        Error::IOError(value)
    }
}

impl From<vmem::errors::Error> for Error {
    fn from(value: vmem::errors::Error) -> Self {
        Error::VMemError(value)
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Error::ElfError(err) => err.fmt(f),
            Error::IOError(err) => err.fmt(f),
            Error::VMemError(err) => err.fmt(f),
            Error::NotElf64(err) => err.fmt(f),
            Error::NotExecutable(err) => err.fmt(f),
            Error::NotRiscv(err) => err.fmt(f),
            Error::DynamicLinkingNotSupported(err) => err.fmt(f),
            Error::InvalidStructure(err) => err.fmt(f),
        }
    }
}

pub type ProcResult<T> = Result<T, Error>;
