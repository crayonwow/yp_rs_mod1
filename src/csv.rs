use crate::{
    error::Result,
    model::Transaction,
    types::{Transactions, TxReader, TxWriter, transactions},
};
use std::io::{BufRead, Write};

pub struct Reader<T> {
    buf: T,
    header_read: bool,
}

impl<T: BufRead> TxReader for Reader<T> {
    fn read_tx(&mut self) -> Result<Option<Transaction>> {
        let mut buf = String::new();
        if self.buf.read_line(&mut buf)? == 0 {
            return Ok(None);
        }

        if buf.ends_with('\n') {
            buf.pop();
            if buf.ends_with('\r') {
                buf.pop();
            }
        }
        if !self.header_read {
            self.header_read = true;
            return self.read_tx();
        }

        Ok(Some(Transaction::parse_csv(&buf)?))
    }
}

impl<T: BufRead> Reader<T> {
    pub fn new(file: T) -> Self {
        Self {
            buf: file,
            header_read: false,
        }
    }

    /// Итератор по транзакциям.
    pub fn transactions(self) -> Transactions<Self>
    where
        Self: Sized,
    {
        transactions(self)
    }
}

pub struct Writer<T: Write> {
    inner: T,
    header_written: bool,
}

impl<T: Write> Writer<T> {
    pub fn new(inner: T) -> Self {
        Self {
            inner,
            header_written: false,
        }
    }
}

impl<T: Write> TxWriter for Writer<T> {
    fn write_tx(&mut self, tx: &Transaction) -> Result<()> {
        if !self.header_written {
            self.inner
                .write_all("date,category,kind,amount\n".as_bytes())?;
            self.header_written = true;
        }
        self.inner.write_all(tx.format_csv().as_bytes())?;
        self.inner.write_all(b"\n")?;
        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::{
        Error, Money, Transaction, TransactionKind,
        csv::{Reader, Writer},
        types::TxWriter,
    };
    use std::io::Cursor;

    #[test]
    fn test_read_csv() {
        let c = Cursor::new(
            "date,category,kind,amount
2026-04-01,salary,income,120000
2026-04-02,rent,expense,40000",
        );

        let transactions: Vec<Transaction> =
            Reader::new(c).transactions().map(|t| t.unwrap()).collect();

        assert_eq!(
            transactions,
            vec![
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
                )
            ]
        )
    }

    #[test]
    fn test_write_csv() {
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
        for t in transactions {
            writer.write_tx(&t).unwrap();
        }
        let want = "date,category,kind,amount
2026-04-01,salary,income,120000
2026-04-02,rent,expense,40000
";

        assert_eq!(str::from_utf8(&c.into_inner()).unwrap(), want)
    }

    #[test]
    fn test_read_csv_wrong_field_count() {
        let c = Cursor::new("date,category,kind,amount\n2026-04-01,salary,income\n");

        let error = Reader::new(c).transactions().next().unwrap().unwrap_err();

        assert!(matches!(error, Error::InvalidSplit { got: 3, want: 4 }));
    }
}
