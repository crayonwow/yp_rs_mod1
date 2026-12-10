/// Бинарный формат: длина записи (i64 LE), затем дата, тип, сумма и категория.
pub mod bin;
/// csv: заголовок и по одной транзакции на строку через запятую.
pub mod csv;
/// Ошибки библиотеки и тип `Result`.
pub mod error;
/// Форматы файлов и выбор читателя или писателя во время выполнения.
pub mod format;
/// Транзакция, её сумма, тип операции, сравнение и различия.
pub mod model;
/// Текстовый формат: по одной транзакции на строку через `;`.
pub mod text;
/// Трейты чтения и записи, итератор по транзакциям.
pub mod types;

pub use error::{Error, Field, Result};
pub use format::{AnyReader, AnyWriter, Format};
pub use model::{Difference, Money, Transaction, TransactionKind};
pub use types::{TxReader, TxWriter};
