use crate::{
    error::Result,
    model::Transaction,
    types::{Transactions, TxReader, TxWriter, transactions},
};
use std::io::{BufRead, Write};

/// Построчный читатель текстового формата; пустые строки пропускаются.
pub struct Reader<T> {
    buf: T,
    line: usize,
}

impl<T: BufRead> TxReader for Reader<T> {
    fn read_tx(&mut self) -> Result<Option<Transaction>> {
        loop {
            let mut buf = String::new();
            if self.buf.read_line(&mut buf)? == 0 {
                return Ok(None);
            }

            self.line += 1;

            if buf.ends_with('\n') {
                buf.pop();
                if buf.ends_with('\r') {
                    buf.pop();
                }
            }

            if buf.trim().is_empty() {
                continue;
            }

            return Transaction::parse_text(&buf)
                .map(Some)
                .map_err(|error| error.at_line(self.line));
        }
    }
}

impl<T: BufRead> Reader<T> {
    /// Читать текстовый формат из любого `BufRead`.
    pub fn new(file: T) -> Self {
        Self { buf: file, line: 0 }
    }

    /// Итератор по транзакциям; ошибки разбора приходят элементами итератора.
    pub fn transactions(self) -> Transactions<Self>
    where
        Self: Sized,
    {
        transactions(self)
    }
}

/// Писатель текстового формата: записи разделяются переводом строки.
pub struct Writer<T: Write> {
    inner: T,
    record_written: bool,
}

impl<T: Write> Writer<T> {
    /// Писать текстовый формат в любой `Write`.
    pub fn new(inner: T) -> Self {
        Self {
            inner,
            record_written: false,
        }
    }
}

impl<T: Write> TxWriter for Writer<T> {
    fn write_tx(&mut self, tx: &Transaction) -> Result<()> {
        if self.record_written {
            self.inner.write_all(b"\n")?;
        }
        self.inner.write_all(tx.format_text().as_bytes())?;
        self.record_written = true;
        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::{
        Error, Money, Result, Transaction, TransactionKind,
        text::{Reader, Writer},
        types::TxWriter,
    };
    use std::io::Cursor;

    #[test]
    fn test_parse_text() {
        let c = Cursor::new(
            "2026-04-01;salary;income;120000
2026-04-02;rent;expense;40000",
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
    fn test_write_text() {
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
        let want = "2026-04-01;salary;income;120000
2026-04-02;rent;expense;40000";

        assert_eq!(str::from_utf8(&c.into_inner()).unwrap(), want)
    }

    #[test]
    fn test_read_text_wrong_field_count() {
        let c = Cursor::new("2026-04-01;salary;income\n");

        let error = Reader::new(c).transactions().next().unwrap().unwrap_err();

        assert_eq!(error.line(), Some(1));
        assert!(matches!(
            error,
            Error::AtLine { source, .. }
                if matches!(*source, Error::InvalidSplit { got: 3, want: 4 })
        ));
    }

    #[test]
    fn test_read_text_skips_blank_lines() {
        let c = Cursor::new(
            "
2026-04-01;salary;income;120000

2026-04-02;rent;expense;40000
",
        );

        let transactions: Vec<Transaction> = Reader::new(c)
            .transactions()
            .collect::<Result<Vec<_>>>()
            .unwrap();

        assert_eq!(transactions.len(), 2);
    }
}
