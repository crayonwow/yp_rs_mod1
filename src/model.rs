use crate::types::Result;
use chrono::{DateTime, NaiveDate, NaiveTime, TimeDelta};
use std::{fmt::Display, ops::Add, str};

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

impl From<&str> for TransactionKind {
    fn from(value: &str) -> Self {
        match value {
            "expense" => TransactionKind::Expence,
            "income" => TransactionKind::Income,
            _ => TransactionKind::Undefined,
        }
    }
}

impl From<&[u8]> for TransactionKind {
    fn from(value: &[u8]) -> Self {
        match value {
            b"expense" => TransactionKind::Expence,
            b"income" => TransactionKind::Income,
            _ => TransactionKind::Undefined,
        }
    }
}

impl From<i64> for TransactionKind {
    fn from(value: i64) -> Self {
        match value {
            0 => TransactionKind::Expence,
            1 => TransactionKind::Income,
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
    pub fn new(date: NaiveDate, kind: TransactionKind, amount: Money, category: &[u8]) -> Self {
        Self {
            date,
            kind,
            amount,
            category: String::from_utf8_lossy(category).to_string(),
        }
    }

    pub fn parse_csv(source: &[u8]) -> Result<Self> {
        let split: Vec<&[u8]> = source.split(|&b| b == b',').collect();

        Ok(Transaction::new(
            chrono::NaiveDate::parse_from_str(str::from_utf8(split[0])?, Self::DATE_FORMAT)?,
            TransactionKind::from(split[2]),
            Money::new(str::from_utf8(split[3])?.parse::<i64>()?),
            split[1],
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

    pub fn parse_text(source: &[u8]) -> Result<Self> {
        let split: Vec<&[u8]> = source.split(|&b| b == b';').collect();

        Ok(Transaction::new(
            chrono::NaiveDate::parse_from_str(str::from_utf8(split[0])?, Self::DATE_FORMAT)?,
            TransactionKind::from(split[2]),
            Money::new(str::from_utf8(split[3])?.parse::<i64>()?),
            split[1],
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
    }

    pub fn parse_bin(input: &mut &[u8]) -> Result<Self> {
        let s = read_le_i64(input)?;
        let k = read_le_i64(input)?;
        let a = read_le_i64(input)?;
        let c = input;

        let s = DateTime::UNIX_EPOCH.add(TimeDelta::seconds(s));

        Ok(Transaction::new(
            s.date_naive(),
            TransactionKind::from(k),
            Money::new(a),
            c,
        ))
    }

    pub fn format_bin(self) -> Vec<u8> {
        const BASE_SIZE: usize = 24;

        let s: i64 = DateTime::UNIX_EPOCH
            .signed_duration_since(self.date.and_time(NaiveTime::MIN).and_utc())
            .num_seconds();
        let k: i64 = self.kind.into();
        let a: i64 = self.amount.amount;
        let c = self.category.clone().into_bytes();
        let l = BASE_SIZE + c.len();

        let mut v: Vec<u8> = Vec::with_capacity(l);
        v.extend_from_slice(&s.to_le_bytes());
        v.extend_from_slice(&k.to_le_bytes());
        v.extend_from_slice(&a.to_le_bytes());
        v.extend_from_slice(&c);

        v
    }
}

fn read_le_i64(input: &mut &[u8]) -> Result<i64> {
    let (int_bytes, rest) = input.split_at(size_of::<i64>());
    *input = rest;
    let n = int_bytes.try_into()?;
    Ok(i64::from_le_bytes(n))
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
            "salary".as_bytes(),
        );
        assert_eq!(t.format_csv(), "2026-04-01,salary,income,120000")
    }

    #[test]
    fn test_parse_csv() {
        let t = Transaction::parse_csv(b"2026-04-01,salary,income,120000").unwrap();
        assert_eq!(
            t,
            Transaction::new(
                chrono::NaiveDate::parse_from_str("2026-04-01", "%Y-%m-%d").unwrap(),
                TransactionKind::Income,
                Money::new(120000),
                "salary".as_bytes(),
            )
        )
    }

    #[test]
    fn test_format_text() {
        let t = Transaction::new(
            chrono::NaiveDate::parse_from_str("2026-04-01", "%Y-%m-%d").unwrap(),
            TransactionKind::Income,
            Money::new(120000),
            "salary".as_bytes(),
        );
        assert_eq!(t.format_text(), "2026-04-01;salary;income;120000")
    }

    #[test]
    fn test_parse_text() {
        let t = Transaction::parse_text(b"2026-04-01;salary;income;120000").unwrap();
        assert_eq!(
            t,
            Transaction::new(
                chrono::NaiveDate::parse_from_str("2026-04-01", "%Y-%m-%d").unwrap(),
                TransactionKind::Income,
                Money::new(120000),
                "salary".as_bytes(),
            )
        )
    }
}
