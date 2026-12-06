use crate::{
    Error, Result, Transaction,
    types::{TXReader, TXWriter, Transactions, transactions},
};
use std::io::{BufRead, Write};

pub struct Reader<T> {
    buf: T,
}

impl<T: BufRead> Reader<T> {
    pub fn new(file: T) -> Self {
        Self { buf: file }
    }

    pub fn transactions(self) -> Transactions<Self>
    where
        Self: Sized,
    {
        transactions(self)
    }
}

impl<T: BufRead> TXReader for Reader<T> {
    fn read_tx(&mut self) -> Result<Option<Transaction>> {
        let mut buffer = [0; size_of::<i64>()];
        match self.buf.read_exact(&mut buffer[..]) {
            Ok(_) => (),
            Err(e) => match e.kind() {
                std::io::ErrorKind::UnexpectedEof => return Ok(None),
                _ => return Err(Error::new(&e.to_string())),
            },
        };

        let lenght: i64 = i64::from_le_bytes(buffer);
        let mut tx_buffer = Vec::new();
        tx_buffer.resize_with(lenght as usize, Default::default);

        match self.buf.read_exact(&mut tx_buffer[..]) {
            Ok(_) => Ok(Some(Transaction::parse_bin(&mut &tx_buffer[..])?)),
            Err(e) => Err(Error::new(&e.to_string())),
        }
    }
}

pub struct Writer<T: Write> {
    inner: T,
}

impl<T: Write> Writer<T> {
    pub fn new(inner: T) -> Self {
        Self { inner }
    }
}

impl<T: Write> TXWriter for Writer<T> {
    fn write_tx(&mut self, tx: &Transaction) -> Result<()> {
        let tx_bin = tx.format_bin();
        let length = tx_bin.len();

        self.inner.write_all(&length.to_le_bytes()[..])?;
        self.inner.write_all(&tx_bin[..])?;

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use std::io::{Cursor, Seek};

    use crate::{
        Money, Transaction, TransactionKind,
        bin::{Reader, Writer},
        types::TXWriter,
    };

    #[test]
    fn test_write_read() {
        let mut c = Cursor::new(Vec::new());

        let mut writer = Writer::new(&mut c);
        let transactions: Vec<Transaction> = vec![
            Transaction::new(
                chrono::NaiveDate::parse_from_str("2026-04-01", "%Y-%m-%d").unwrap(),
                TransactionKind::Income,
                Money::new(120000),
                "salary",
            ),
            Transaction::new(
                chrono::NaiveDate::parse_from_str("2026-04-02", "%Y-%m-%d").unwrap(),
                TransactionKind::Expence,
                Money::new(40000),
                "rent",
            ),
        ];
        for t in &transactions {
            writer.write_tx(t).unwrap();
        }

        c.seek(std::io::SeekFrom::Start(0)).unwrap();

        let transactions_out: Vec<Transaction> =
            Reader::new(c).transactions().map(|t| t.unwrap()).collect();
        assert_eq!(transactions, transactions_out)
    }
}
