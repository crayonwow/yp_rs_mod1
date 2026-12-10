use std::error::Error as StdError;
use std::{array, io, str};

/// Результат операций библиотеки: значение или `Error`.
pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Поле транзакции, на котором не удался разбор.
pub enum Field {
    Date,
    Category,
    Kind,
    Amount,
}

impl std::fmt::Display for Field {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Field::Date => "date",
            Field::Category => "category",
            Field::Kind => "kind",
            Field::Amount => "amount",
        })
    }
}

#[derive(Debug)]
/// Ошибка библиотеки: ввод-вывод, неизвестный формат, разбор записи,
/// её обрыв или неверное число полей.
pub enum Error {
    Io(io::Error),
    TryFromSliceError(array::TryFromSliceError),
    Utf8Error(str::Utf8Error),
    UndefinedFormat(String),
    UndefinedTransactionKind(String),
    InvalidSplit {
        got: usize,
        want: usize,
    },
    InvalidSize(i64),
    Truncated {
        got: usize,
        want: usize,
    },
    Parse {
        field: Field,
        value: String,
        cause: Option<Box<dyn StdError + Send + Sync>>,
    },
    AtLine {
        line: usize,
        source: Box<Error>,
    },
}

impl Error {
    #[must_use]
    /// Приписать ошибке номер строки (для bin — номер записи).
    /// Уже проставленный номер не перезаписывается.
    pub fn at_line(self, line: usize) -> Self {
        match self {
            Error::AtLine { .. } => self,
            source => Error::AtLine {
                line,
                source: Box::new(source),
            },
        }
    }

    #[must_use]
    /// Номер строки, если ошибка к ней привязана.
    pub fn line(&self) -> Option<usize> {
        match self {
            Error::AtLine { line, .. } => Some(*line),
            _ => None,
        }
    }

    #[must_use]
    /// Поле, на котором сломался разбор, если ошибка про поле.
    pub fn field(&self) -> Option<Field> {
        match self {
            Error::Parse { field, .. } => Some(*field),
            Error::AtLine { source, .. } => source.field(),
            _ => None,
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use Error::*;
        match self {
            Io(error) => error.fmt(f),
            TryFromSliceError(error) => error.fmt(f),
            Utf8Error(error) => error.fmt(f),
            UndefinedFormat(format) => write!(f, "invalid format: {format}"),
            UndefinedTransactionKind(kind) => write!(f, "invalid transaction kind: {kind}"),
            InvalidSplit { got, want } => write!(f, "expected {want} fields, got {got}"),
            InvalidSize(size) => write!(f, "invalid size: {size}"),
            Truncated { got, want } => write!(f, "expected {want} bytes, got {got}"),
            Parse { field, value, .. } => write!(f, "invalid {field} '{value}'"),
            AtLine { line, source } => write!(f, "line {line}: {source}"),
        }
    }
}

impl StdError for Error {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        use Error::*;
        match self {
            Io(error) => Some(error),
            TryFromSliceError(error) => Some(error),
            Utf8Error(error) => Some(error),
            Parse {
                cause: Some(cause), ..
            } => Some(cause.as_ref()),
            AtLine { source, .. } => Some(source.as_ref()),
            _ => None,
        }
    }
}

impl From<io::Error> for Error {
    fn from(value: io::Error) -> Self {
        Error::Io(value)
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
