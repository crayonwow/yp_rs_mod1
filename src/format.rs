use crate::{
    bin, csv,
    error::{Error, Result},
    model::Transaction,
    text,
    types::{TxReader, TxWriter},
};

use std::{
    ffi::OsStr,
    fmt::Display,
    io::{BufRead, Write},
    path::Path,
    str::FromStr,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Csv,
    Text,
    Bin,
}

impl Format {
    pub fn extension(&self) -> &'static str {
        match self {
            Format::Csv => "csv",
            Format::Text => "txt",
            Format::Bin => "bin",
        }
    }
    pub fn from_path(path: &Path) -> Result<Self> {
        let ext = path
            .extension()
            .and_then(OsStr::to_str)
            .ok_or_else(|| Error::UndefinedFormat(path.display().to_string()))?;
        ext.parse()
    }
}

impl FromStr for Format {
    type Err = Error;

    fn from_str(source: &str) -> Result<Self> {
        match source {
            "csv" => Ok(Format::Csv),
            "txt" => Ok(Format::Text),
            "bin" => Ok(Format::Bin),
            _ => Err(Error::UndefinedFormat(source.to_string())),
        }
    }
}

impl Display for Format {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str = match self {
            Format::Csv => "csv",
            Format::Text => "txt",
            Format::Bin => "bin",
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
    pub fn new(source: T, format: Format) -> Self {
        match format {
            Format::Csv => AnyReader::Csv(csv::Reader::new(source)),
            Format::Text => AnyReader::Text(text::Reader::new(source)),
            Format::Bin => AnyReader::Bin(bin::Reader::new(source)),
        }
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
    pub fn new(destination: T, format: Format) -> Self {
        match format {
            Format::Csv => AnyWriter::Csv(csv::Writer::new(destination)),
            Format::Text => AnyWriter::Text(text::Writer::new(destination)),
            Format::Bin => AnyWriter::Bin(bin::Writer::new(destination)),
        }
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
