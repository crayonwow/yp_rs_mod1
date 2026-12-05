use crate::{Error, Result, Transaction};
use std::io::{BufReader, Read, Write};

pub struct Reader<T> {
    buf: BufReader<T>,
}

impl<T: Read> Reader<T> {
    pub fn new(file: T) -> Self {
        Self {
            buf: BufReader::new(file),
        }
    }
}

impl<T: Read> Iterator for Reader<T> {
    type Item = Result<Transaction>;

    fn next(&mut self) -> Option<Self::Item> {
        let mut buffer = [0; size_of::<i64>()];
        match self.buf.read_exact(&mut buffer[..]) {
            Ok(_) => (),
            Err(e) => match e.kind() {
                std::io::ErrorKind::UnexpectedEof => return None,
                _ => return Some(Err(Error::new(e.to_string()))),
            },
        };

        let lenght: i64 = i64::from_le_bytes(buffer);
        let mut tx_buffer = Vec::new();
        tx_buffer.resize_with(lenght as usize, Default::default);

        match self.buf.read_exact(&mut tx_buffer[..]) {
            Ok(_) => Some(Transaction::parse_bin(&mut &tx_buffer[..])),
            Err(e) => Some(Err(Error::new(e.to_string()))),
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

    pub fn write_tx(&mut self, tx: &Transaction) -> Result<()> {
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

        let reader = Reader::new(c);

        let transactions_out: Vec<Transaction> = reader.map(|t| t.unwrap()).collect();
        assert_eq!(transactions, transactions_out)
    }
}

// [Transaction { date: 2026-04-01, kind: Income, amount: Money { amount: 120000 }, category: "salary" }, Transaction { date: 2026-04-02, kind: Expence, amount: Money { amount: 40000 }, category: "rent" }]
// [Transaction { date: 2026-04-01, kind: Undefined, amount: Money { amount: 120000 }, category: "salary" }, Transaction { date: 2026-04-02, kind: Income, amount: Money { amount: 40000 }, category: "rent" }]
