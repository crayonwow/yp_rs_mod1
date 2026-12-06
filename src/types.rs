use std::array::TryFromSliceError;
use std::fmt::Display;
use std::num::ParseIntError;
use std::result;
use std::str::Utf8Error;

use crate::Transaction;

pub type Result<T> = result::Result<T, Error>;

#[derive(Debug)]
pub struct Error {
    pub msg: String,
}

impl Error {
    pub fn new(msg: &str) -> Self {
        Self {
            msg: msg.to_string(),
        }
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}
impl From<std::io::Error> for Error {
    fn from(value: std::io::Error) -> Self {
        Error::new(&value.to_string())
    }
}

impl From<chrono::ParseError> for Error {
    fn from(value: chrono::ParseError) -> Self {
        Error::new(&value.to_string())
    }
}

impl From<ParseIntError> for Error {
    fn from(value: ParseIntError) -> Self {
        Error::new(&value.to_string())
    }
}

impl From<TryFromSliceError> for Error {
    fn from(value: TryFromSliceError) -> Self {
        Error::new(&value.to_string())
    }
}
impl From<Utf8Error> for Error {
    fn from(value: Utf8Error) -> Self {
        Error::new(&value.to_string())
    }
}

pub trait TxReader {
    fn read_tx(&mut self) -> Result<Option<Transaction>>;
}

pub trait TxWriter {
    fn write_tx(&mut self, tx: &Transaction) -> Result<()>;
}

pub struct Transactions<T> {
    txs: T,
}

impl<T: TxReader> Iterator for Transactions<T> {
    type Item = Result<Transaction>;

    fn next(&mut self) -> Option<Self::Item> {
        self.txs.read_tx().transpose()
    }
}
pub(super) const fn transactions<T>(txs: T) -> Transactions<T> {
    Transactions { txs }
}
