use crate::{
    error::{Error, Result},
    model::Transaction,
    types::{Transactions, TxReader, TxWriter, transactions},
};

use std::io::{BufRead, Write};

const MAX_LENGTH: i64 = 1024;

/// Читатель bin: запись = длина (i64 LE) и сама запись.
pub struct Reader<T> {
    buf: T,
    record: usize,
}

impl<T: BufRead> Reader<T> {
    /// Читать bin из любого `BufRead`.
    pub fn new(file: T) -> Self {
        Self {
            buf: file,
            record: 0,
        }
    }

    /// Итератор по транзакциям; ошибки разбора приходят элементами итератора.
    pub fn transactions(self) -> Transactions<Self>
    where
        Self: Sized,
    {
        transactions(self)
    }
}

impl<T: BufRead> TxReader for Reader<T> {
    fn read_tx(&mut self) -> Result<Option<Transaction>> {
        const HEADER_SIZE: usize = size_of::<i64>();
        let mut buffer = [0; HEADER_SIZE];
        let mut read = 0;

        while read < HEADER_SIZE {
            match self.buf.read(&mut buffer[read..]) {
                Ok(0) if read == 0 => return Ok(None),
                Ok(0) => {
                    return Err(Error::Truncated {
                        got: read,
                        want: HEADER_SIZE,
                    });
                }
                Ok(bytes) => read += bytes,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e.into()),
            }
        }

        let lenght: i64 = i64::from_le_bytes(buffer);
        if !(0..MAX_LENGTH).contains(&lenght) {
            return Err(Error::InvalidSize(lenght));
        }

        let mut tx_buffer = Vec::new();
        tx_buffer.resize_with(lenght as usize, Default::default);
        let want = tx_buffer.len();
        let mut filled = 0;

        while filled < want {
            match self.buf.read(&mut tx_buffer[filled..]) {
                Ok(0) => {
                    return Err(Error::Truncated { got: filled, want });
                }
                Ok(bytes) => filled += bytes,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e.into()),
            }
        }

        self.record += 1;

        Transaction::parse_bin(&mut &tx_buffer[..])
            .map(Some)
            .map_err(|error| error.at_line(self.record))
    }
}

/// Писатель bin: длина записи и сама запись.
pub struct Writer<T: Write> {
    inner: T,
}

impl<T: Write> Writer<T> {
    /// Писать bin в любой `Write`.
    pub fn new(inner: T) -> Self {
        Self { inner }
    }
}

impl<T: Write> TxWriter for Writer<T> {
    fn write_tx(&mut self, tx: &Transaction) -> Result<()> {
        let tx_bin = tx.format_bin();
        let length = tx_bin.len();

        self.inner.write_all(&(length as i64).to_le_bytes()[..])?;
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
        types::TxWriter,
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

    #[test]
    fn test_read_empty_input_is_none() {
        let mut reader = Reader::new(Cursor::new(Vec::new())).transactions();
        assert!(reader.next().is_none());
    }

    #[test]
    fn test_read_returns_none_after_last_record() {
        let tx = Transaction::new(
            chrono::NaiveDate::parse_from_str("2026-04-01", "%Y-%m-%d").unwrap(),
            TransactionKind::Income,
            Money::new(120000),
            "salary",
        );

        let mut bytes = Vec::new();
        Writer::new(&mut bytes).write_tx(&tx).unwrap();

        let mut reader = Reader::new(Cursor::new(bytes)).transactions();
        assert_eq!(reader.next().unwrap().unwrap(), tx);
        assert!(reader.next().is_none());
    }

    #[test]
    fn test_read_truncated_payload() {
        let mut bytes = 10_i64.to_le_bytes().to_vec();
        bytes.extend_from_slice(&[1, 2, 3]);

        let mut reader = Reader::new(Cursor::new(bytes)).transactions();
        let error = reader.next().unwrap().unwrap_err();
        assert!(matches!(
            error,
            crate::Error::Truncated { got: 3, want: 10 }
        ));
    }

    #[test]
    fn test_read_truncated_payload_without_bytes() {
        let bytes = 5_i64.to_le_bytes().to_vec();

        let mut reader = Reader::new(Cursor::new(bytes)).transactions();
        let error = reader.next().unwrap().unwrap_err();
        assert!(matches!(error, crate::Error::Truncated { got: 0, want: 5 }));
    }

    #[test]
    fn test_read_truncated_header() {
        let bytes = vec![1_u8, 2, 3];

        let mut reader = Reader::new(Cursor::new(bytes)).transactions();
        let error = reader.next().unwrap().unwrap_err();
        assert!(matches!(error, crate::Error::Truncated { got: 3, want: 8 }));
    }
}
