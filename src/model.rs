use crate::types::{Error, Result};
use chrono::{DateTime, NaiveDate, NaiveTime};
use std::fmt::Display;

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum TransactionKind {
    Undefined,
    Expence,
    Income,
}

impl Display for TransactionKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str = match self {
            TransactionKind::Expence => "expense",
            TransactionKind::Income => "income",
            TransactionKind::Undefined => "undefined",
        };
        write!(f, "{}", str,)
    }
}

impl TransactionKind {}

impl From<&str> for TransactionKind {
    fn from(value: &str) -> Self {
        match value {
            "expense" => TransactionKind::Expence,
            "income" => TransactionKind::Income,
            _ => TransactionKind::Undefined,
        }
    }
}

impl From<TransactionKind> for i64 {
    fn from(value: TransactionKind) -> i64 {
        match value {
            TransactionKind::Undefined => 0,
            TransactionKind::Expence => 1,
            TransactionKind::Income => 2,
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Money {
    amount: i64,
}

impl Display for Money {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.amount,)
    }
}

impl Money {
    pub fn new(amount: i64) -> Self {
        Self { amount }
    }
}

impl From<Money> for i64 {
    fn from(value: Money) -> Self {
        value.amount
    }
}

#[derive(Debug, PartialEq)]
pub struct Transaction {
    date: NaiveDate,
    kind: TransactionKind,
    amount: Money,
    category: String,
}

impl Display for Transaction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Transaction: {} {} {} {}",
            self.date, self.kind, self.amount, self.category
        )
    }
}

impl Transaction {
    const DATE_FORMAT: &str = "%Y-%m-%d";
    pub fn new(date: NaiveDate, kind: TransactionKind, amount: Money, category: String) -> Self {
        Self {
            date,
            kind,
            amount,
            category,
        }
    }

    pub fn parse_csv(source: &str) -> Result<Self> {
        let split: Vec<&str> = source.split(",").collect();

        Ok(Transaction::new(
            chrono::NaiveDate::parse_from_str(split[0], Self::DATE_FORMAT)?,
            TransactionKind::from(split[2]),
            Money::new(split[3].parse::<i64>()?),
            split[1].into(),
        ))
    }

    pub fn format_csv(&self) -> String {
        return format!(
            "{},{},{},{}",
            self.date.format(Self::DATE_FORMAT).to_string(),
            self.category,
            self.kind.to_string(),
            self.amount.to_string()
        );
    }

    pub fn parse_text(source: &str) -> Result<Self> {
        let split: Vec<&str> = source.split(";").collect();

        Ok(Transaction::new(
            chrono::NaiveDate::parse_from_str(split[0], Self::DATE_FORMAT)?,
            TransactionKind::from(split[2]),
            Money::new(split[3].parse::<i64>()?),
            split[1].into(),
        ))
    }

    pub fn format_text(&self) -> String {
        return format!(
            "{};{};{};{}",
            self.date.format(Self::DATE_FORMAT).to_string(),
            self.category,
            self.kind.to_string(),
            self.amount.to_string()
        );
        //
    }

    pub fn parse_bin(source: &str) -> Result<Self> {
        let split: Vec<&str> = source.split(";").collect();

        Ok(Transaction::new(
            chrono::NaiveDate::parse_from_str(split[0], Self::DATE_FORMAT)?,
            TransactionKind::from(split[2]),
            Money::new(split[3].parse::<i64>()?),
            split[1].into(),
        ))
    }

    pub fn format_bin(&self) -> String {
        let sec: i64 = DateTime::UNIX_EPOCH
            .signed_duration_since(self.date.and_time(NaiveTime::MIN).and_utc())
            .num_seconds();
        let k: i64 = self.kind.into();
        let a: i64 = self.amount.amount;
        let c: Vec<u8> = self.category.clone().into_bytes();
        let l = 24 + c.len();

        return format!(
            "{};{};{};{}",
            self.date.format(Self::DATE_FORMAT).to_string(),
            self.category,
            self.kind.to_string(),
            self.amount.to_string()
        );
        //
    }
}

#[cfg(test)]
mod test {
    use crate::{Money, Transaction, TransactionKind};

    #[test]
    fn test_format_csv() {
        let t = Transaction::new(
            chrono::NaiveDate::parse_from_str("2026-04-01", "%Y-%m-%d").unwrap(),
            TransactionKind::Income,
            Money::new(120000),
            "salary".into(),
        );
        assert_eq!(t.format_csv(), "2026-04-01,salary,income,120000")
    }

    #[test]
    fn test_parse_csv() {
        let t = Transaction::parse_csv(&"2026-04-01,salary,income,120000").unwrap();
        assert_eq!(
            t,
            Transaction::new(
                chrono::NaiveDate::parse_from_str("2026-04-01", "%Y-%m-%d").unwrap(),
                TransactionKind::Income,
                Money::new(120000),
                "salary".into(),
            )
        )
    }

    #[test]
    fn test_format_text() {
        let t = Transaction::new(
            chrono::NaiveDate::parse_from_str("2026-04-01", "%Y-%m-%d").unwrap(),
            TransactionKind::Income,
            Money::new(120000),
            "salary".into(),
        );
        assert_eq!(t.format_text(), "2026-04-01;salary;income;120000")
    }

    #[test]
    fn test_parse_text() {
        let t = Transaction::parse_text(&"2026-04-01;salary;income;120000").unwrap();
        assert_eq!(
            t,
            Transaction::new(
                chrono::NaiveDate::parse_from_str("2026-04-01", "%Y-%m-%d").unwrap(),
                TransactionKind::Income,
                Money::new(120000),
                "salary".into(),
            )
        )
    }
}
