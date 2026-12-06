use crate::{
    Error, Result, Transaction, bin, csv, text,
    types::{TxReader, TxWriter},
};
use std::{
    fmt::Display,
    io::{BufRead, Write},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Undefined,
    Csv,
    Text,
    Bin,
}

impl From<&str> for Format {
    fn from(value: &str) -> Self {
        match value {
            "csv" => Format::Csv,
            "txt" => Format::Text,
            "bin" => Format::Bin,
            _ => Format::Undefined,
        }
    }
}

// impl Display for Format {
//     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
//         write!(f, "{}", self.msg)
//     }
// }

impl Format {
    // pub fn from_str(source: &str) -> Result<Self> {
    //     match source {
    //         "csv" => Ok(Format::Csv),
    //         "txt" => Ok(Format::Text),
    //         "bin" => Ok(Format::Bin),
    //         _ => Err(Error::new(&format!("unknown format: {source}"))),
    //     }
    // }

    pub fn extension(&self) -> &'static str {
        match self {
            Format::Csv => "csv",
            Format::Text => "txt",
            Format::Bin => "bin",
            Format::Undefined => "",
        }
    }
}

impl Display for Format {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str = match self {
            Format::Csv => "csv",
            Format::Text => "txt",
            Format::Bin => "bin",
            Format::Undefined => "",
        };
        write!(f, "{}", str,)
    }
}

pub enum AnyReader<T> {
    Csv(csv::Reader<T>),
    Text(text::Reader<T>),
    Bin(bin::Reader<T>),
}

impl<T: BufRead> TxReader for AnyReader<T> {
    fn read_tx(&mut self) -> Result<Option<Transaction>> {
        match self {
            AnyReader::Csv(reader) => reader.read_tx(),
            AnyReader::Text(reader) => reader.read_tx(),
            AnyReader::Bin(reader) => reader.read_tx(),
        }
    }
}

impl<T: BufRead> AnyReader<T> {
    pub fn new(source: T, format: Format) -> Result<Self> {
        Ok(match format {
            Format::Csv => AnyReader::Csv(csv::Reader::new(source)),
            Format::Text => AnyReader::Text(text::Reader::new(source)),
            Format::Bin => AnyReader::Bin(bin::Reader::new(source)),
            _ => return Err(Error::new("Undefined format")),
        })
    }
}

impl<T: BufRead> Iterator for AnyReader<T> {
    type Item = Result<Transaction>;

    fn next(&mut self) -> Option<Self::Item> {
        self.read_tx().transpose()
    }
}

pub enum AnyWriter<T: Write> {
    Csv(csv::Writer<T>),
    Text(text::Writer<T>),
    Bin(bin::Writer<T>),
}

impl<T: Write> AnyWriter<T> {
    pub fn new(destination: T, format: Format) -> Result<Self> {
        Ok(match format {
            Format::Csv => AnyWriter::Csv(csv::Writer::new(destination)),
            Format::Text => AnyWriter::Text(text::Writer::new(destination)),
            Format::Bin => AnyWriter::Bin(bin::Writer::new(destination)),
            _ => return Err(Error::new("Undefined format")),
        })
    }
}

impl<T: Write> TxWriter for AnyWriter<T> {
    fn write_tx(&mut self, tx: &Transaction) -> Result<()> {
        match self {
            AnyWriter::Csv(reader) => reader.write_tx(tx),
            AnyWriter::Text(reader) => reader.write_tx(tx),
            AnyWriter::Bin(reader) => reader.write_tx(tx),
        }
    }
}
