use crate::{Error, Result, Transaction};
use std::io::{BufRead, BufReader, Read, Write};

pub struct Reader<T> {
    buf: BufReader<T>,
    header_read: bool,
}

impl<T: Read> Reader<T> {
    pub fn new(file: T) -> Self {
        Self {
            buf: BufReader::new(file),
            header_read: false,
        }
    }
}

impl<T: Read> Iterator for Reader<T> {
    type Item = Result<Transaction>;

    fn next(&mut self) -> Option<Self::Item> {
        let mut buf = String::new();
        match self.buf.read_line(&mut buf) {
            Ok(0) => None,
            Ok(_n) => {
                if buf.ends_with('\n') {
                    buf.pop();
                    if buf.ends_with('\r') {
                        buf.pop();
                    }
                }

                if !self.header_read {
                    self.header_read = true;
                    return self.next();
                }
                Some(Transaction::parse_csv(buf.as_bytes()))
            }
            Err(e) => Some(Err(Error::new(e.to_string()))),
        }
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

    pub fn write_tx(&mut self, tx: &Transaction) -> Result<()> {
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
        Money, Transaction, TransactionKind,
        csv::{Reader, Writer},
    };
    use std::io::Cursor;

    #[test]
    fn test_read_csv() {
        let c = Cursor::new(
            "date,category,kind,amount
2026-04-01,salary,income,120000
2026-04-02,rent,expense,40000",
        );

        let reader = Reader::new(c);
        let transactions: Vec<Transaction> = reader
            .filter(|r| matches!(r, Ok(_)))
            .map(|t| t.unwrap())
            .collect();

        assert_eq!(
            transactions,
            vec![
                Transaction::new(
                    chrono::NaiveDate::parse_from_str("2026-04-01", "%Y-%m-%d").unwrap(),
                    TransactionKind::Income,
                    Money::new(120000),
                    "salary".as_bytes(),
                ),
                Transaction::new(
                    chrono::NaiveDate::parse_from_str("2026-04-02", "%Y-%m-%d").unwrap(),
                    TransactionKind::Expence,
                    Money::new(40000),
                    "rent".as_bytes(),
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
                "salary".as_bytes(),
            ),
            Transaction::new(
                chrono::NaiveDate::parse_from_str("2026-04-02", "%Y-%m-%d").unwrap(),
                TransactionKind::Expence,
                Money::new(40000),
                "rent".as_bytes(),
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
}
