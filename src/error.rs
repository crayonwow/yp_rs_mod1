use std::{array, io, num, str};

#[derive(Debug)]
enum Error {
    Io(io::Error),
    ParseTime(chrono::ParseError),
    ParseInt(num::ParseIntError),
    TryFromSliceError(array::TryFromSliceError),
    Utf8Error(str::Utf8Error),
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
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        None
    }

    fn cause(&self) -> Option<&dyn std::error::Error> {
        self.source()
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
