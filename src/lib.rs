pub mod bin;
pub mod csv;
pub mod format;
pub mod model;
pub mod text;
pub mod types;

pub use model::{Money, Transaction, TransactionKind};
pub use types::{Error, Result};

mod lib {
    // trait TxReader {}
}
