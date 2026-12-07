use std::{array, io, num, str};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    ParseTime(chrono::ParseError),
    ParseInt(num::ParseIntError),
    TryFromSliceError(array::TryFromSliceError),
    Utf8Error(str::Utf8Error),
    UndefinedFormat(String),
    InvalidSplit { got: usize, want: usize },
    InvalidSize(i64),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use Error::*;
        match self {
            Io(error) => error.fmt(f),
            ParseTime(error) => error.fmt(f),
            ParseInt(error) => error.fmt(f),
            TryFromSliceError(error) => error.fmt(f),
            Utf8Error(error) => error.fmt(f),
            UndefinedFormat(format) => write!(f, "invalid format: {format}"),
            InvalidSplit { got, want } => write!(f, "invalid split size: got {got}, want {want}"),
            InvalidSize(size) => write!(f, "invalid size: {size}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        use Error::*;
        match self {
            Io(error) => Some(error),
            ParseTime(error) => Some(error),
            ParseInt(error) => Some(error),
            TryFromSliceError(error) => Some(error),
            Utf8Error(error) => Some(error),
            UndefinedFormat(_) => None,
            InvalidSplit { got: _, want: _ } => None,
            InvalidSize(_) => None,
        }
    }
}

impl From<io::Error> for Error {
    fn from(value: io::Error) -> Self {
        Error::Io(value)
    }
}

impl From<chrono::ParseError> for Error {
    fn from(value: chrono::ParseError) -> Self {
        Error::ParseTime(value)
    }
}

impl From<std::num::ParseIntError> for Error {
    fn from(value: std::num::ParseIntError) -> Self {
        Error::ParseInt(value)
    }
}

impl From<array::TryFromSliceError> for Error {
    fn from(value: array::TryFromSliceError) -> Self {
        Error::TryFromSliceError(value)
    }
}

impl From<str::Utf8Error> for Error {
    fn from(value: str::Utf8Error) -> Self {
        Error::Utf8Error(value)
    }
}
