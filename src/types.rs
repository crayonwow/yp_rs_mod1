use crate::Transaction;
use crate::error;
use std::result;

pub type Result<T> = result::Result<T, error::Error>;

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
