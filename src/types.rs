use crate::{error::Result, model::Transaction};

/// Источник транзакций: по одной за вызов, `Ok(None)` — данные кончились.
pub trait TxReader {
    fn read_tx(&mut self) -> Result<Option<Transaction>>;
}

/// Приёмник транзакций: пишет одну транзакцию за вызов.
pub trait TxWriter {
    fn write_tx(&mut self, tx: &Transaction) -> Result<()>;
}

/// Адаптер: любой `TxReader` можно перебирать как `Iterator`.
pub struct Transactions<T> {
    txs: T,
}

impl<T: TxReader> Iterator for Transactions<T> {
    type Item = Result<Transaction>;

    fn next(&mut self) -> Option<Self::Item> {
        self.txs.read_tx().transpose()
    }
}
pub(crate) const fn transactions<T>(txs: T) -> Transactions<T> {
    Transactions { txs }
}
