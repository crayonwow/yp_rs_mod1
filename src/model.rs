use crate::error::{Error, Field, Result};
use chrono::{DateTime, NaiveDate, NaiveTime, TimeDelta};
use std::{
    fmt::Display,
    ops::Add,
    str::{self, FromStr},
};

#[derive(Debug, PartialEq, Clone, Copy)]
/// Тип операции: расход или доход.
pub enum TransactionKind {
    Expence,
    Income,
}

impl Display for TransactionKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str = match self {
            TransactionKind::Expence => "expense",
            TransactionKind::Income => "income",
        };
        write!(f, "{}", str,)
    }
}

impl FromStr for TransactionKind {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self> {
        match value {
            "expense" => Ok(TransactionKind::Expence),
            "income" => Ok(TransactionKind::Income),
            _ => Err(Error::UndefinedTransactionKind(value.to_string())),
        }
    }
}

impl TryFrom<i64> for TransactionKind {
    type Error = Error;

    fn try_from(value: i64) -> Result<Self> {
        match value {
            1 => Ok(TransactionKind::Expence),
            2 => Ok(TransactionKind::Income),
            n => Err(Error::UndefinedTransactionKind(n.to_string())),
        }
    }
}

impl From<TransactionKind> for i64 {
    fn from(value: TransactionKind) -> i64 {
        match value {
            TransactionKind::Expence => 1,
            TransactionKind::Income => 2,
        }
    }
}

#[derive(Debug, PartialEq)]
/// Сумма в минимальных единицах.
pub struct Money {
    amount: i64,
}

impl Display for Money {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.amount,)
    }
}

impl Money {
    /// Создать сумму из целого числа минимальных единиц.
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
/// Одна финансовая операция: дата, категория, тип и сумма.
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
    /// Собрать транзакцию из готовых частей.
    pub fn new(date: NaiveDate, kind: TransactionKind, amount: Money, category: &str) -> Self {
        Self {
            date,
            kind,
            amount,
            category: category.to_string(),
        }
    }

    /// Разобрать одну строку csv (`date,category,kind,amount`).
    /// Возвращает `Error::InvalidSplit` при неверном числе полей и
    /// `Error::Parse` с полем и причиной, если поле не разбирается.
    pub fn parse_csv(source: &str) -> Result<Self> {
        Self::parse(source, ",")
    }

    fn parse(source: &str, pred: &str) -> Result<Self> {
        let split: Vec<&str> = source.split(pred).collect();
        if split.len() != 4 {
            return Err(Error::InvalidSplit {
                got: split.len(),
                want: 4,
            });
        }

        let date = chrono::NaiveDate::parse_from_str(split[0], Self::DATE_FORMAT).map_err(|e| {
            Error::Parse {
                field: Field::Date,
                value: split[0].to_string(),
                cause: Some(Box::new(e)),
            }
        })?;
        let kind = TransactionKind::from_str(split[2]).map_err(|_| Error::Parse {
            field: Field::Kind,
            value: split[2].to_string(),
            cause: None,
        })?;
        let amount = split[3].parse::<i64>().map_err(|e| Error::Parse {
            field: Field::Amount,
            value: split[3].to_string(),
            cause: Some(Box::new(e)),
        })?;

        Ok(Transaction::new(date, kind, Money::new(amount), split[1]))
    }

    /// Строка csv без перевода строки в конце.
    pub fn format_csv(&self) -> String {
        format!(
            "{},{},{},{}",
            self.date.format(Self::DATE_FORMAT),
            self.category,
            self.kind,
            self.amount
        )
    }

    /// Разобрать одну строку текстового формата (`date;category;kind;amount`).
    /// Ошибки те же, что у `parse_csv`.
    pub fn parse_text(source: &str) -> Result<Self> {
        Self::parse(source, ";")
    }

    /// Строка текстового формата без перевода строки в конце.
    pub fn format_text(&self) -> String {
        format!(
            "{};{};{};{}",
            self.date.format(Self::DATE_FORMAT),
            self.category,
            self.kind,
            self.amount
        )
    }

    /// Разобрать одну bin-запись, сдвигая переданный срез вперёд.
    /// Возвращает `Error::Truncated` при обрыве записи и
    /// `Error::Parse` с полем, если тип операции неизвестен.
    pub fn parse_bin(input: &mut &[u8]) -> Result<Self> {
        let s = read_le_i64(input)?;
        let k = read_le_i64(input)?;
        let a = read_le_i64(input)?;
        let c = str::from_utf8(input)?;

        let s = DateTime::UNIX_EPOCH.add(TimeDelta::seconds(s));
        let kind = TransactionKind::try_from(k).map_err(|_| Error::Parse {
            field: Field::Kind,
            value: k.to_string(),
            cause: None,
        })?;

        Ok(Transaction::new(s.date_naive(), kind, Money::new(a), c))
    }

    /// Одна bin-запись: дата, тип и сумма по 8 байт LE, затем категория.
    pub fn format_bin(&self) -> Vec<u8> {
        const BASE_SIZE: usize = size_of::<i64>() * 3;

        let s: i64 = self
            .date
            .and_time(NaiveTime::MIN)
            .and_utc()
            .signed_duration_since(DateTime::UNIX_EPOCH)
            .num_seconds();
        let k: i64 = self.kind.into();
        let a: i64 = self.amount.amount;
        let c = self.category.as_bytes();

        let l = BASE_SIZE + c.len();

        let mut v: Vec<u8> = Vec::with_capacity(l);
        v.extend_from_slice(&s.to_le_bytes());
        v.extend_from_slice(&k.to_le_bytes());
        v.extend_from_slice(&a.to_le_bytes());
        v.extend_from_slice(c);

        v
    }

    /// Сравнить с другой транзакцией.
    /// Возвращает `None`, если все поля совпали, иначе список различий по полям.
    pub fn cmp(self, rhs: Transaction) -> Option<Vec<Difference>> {
        let mut d = Vec::new();
        if self.date != rhs.date {
            d.push(Difference::Date(self.date, rhs.date));
        }

        if self.kind != rhs.kind {
            d.push(Difference::Kind(self.kind, rhs.kind));
        }

        if self.amount != rhs.amount {
            d.push(Difference::Amount(self.amount, rhs.amount));
        }

        if self.category != rhs.category {
            d.push(Difference::Category(self.category, rhs.category));
        }

        if d.is_empty() {
            return None;
        }
        Some(d)
    }
}

/// Различие в одном поле: значение слева и значение справа.
pub enum Difference {
    Date(NaiveDate, NaiveDate),
    Kind(TransactionKind, TransactionKind),
    Amount(Money, Money),
    Category(String, String),
}

impl Display for Difference {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Difference::Date(a, b) => write!(f, "date: {a} != {b}"),
            Difference::Kind(a, b) => write!(f, "kind: {a} != {b}"),
            Difference::Amount(a, b) => write!(f, "amount: {a} != {b}"),
            Difference::Category(a, b) => write!(f, "category: {a} != {b}"),
        }
    }
}

fn read_le_i64(input: &mut &[u8]) -> Result<i64> {
    let (int_bytes, rest) = match input.split_at_checked(size_of::<i64>()) {
        Some((a, b)) => (a, b),
        None => {
            return Err(Error::Truncated {
                got: input.len(),
                want: size_of::<i64>(),
            });
        }
    };

    *input = rest;
    let n = int_bytes.try_into()?;
    Ok(i64::from_le_bytes(n))
}

#[cfg(test)]
mod test {
    use crate::{Error, Field, Money, Transaction, TransactionKind};

    #[test]
    fn test_format_csv() {
        let t = Transaction::new(
            chrono::NaiveDate::parse_from_str("2026-04-01", "%Y-%m-%d").unwrap(),
            TransactionKind::Income,
            Money::new(120000),
            "salary",
        );
        assert_eq!(t.format_csv(), "2026-04-01,salary,income,120000")
    }

    #[test]
    fn test_parse_csv() {
        let t = Transaction::parse_csv("2026-04-01,salary,income,120000").unwrap();
        assert_eq!(
            t,
            Transaction::new(
                chrono::NaiveDate::parse_from_str("2026-04-01", "%Y-%m-%d").unwrap(),
                TransactionKind::Income,
                Money::new(120000),
                "salary",
            )
        )
    }

    #[test]
    fn test_format_text() {
        let t = Transaction::new(
            chrono::NaiveDate::parse_from_str("2026-04-01", "%Y-%m-%d").unwrap(),
            TransactionKind::Income,
            Money::new(120000),
            "salary",
        );
        assert_eq!(t.format_text(), "2026-04-01;salary;income;120000")
    }

    #[test]
    fn test_parse_text() {
        let t = Transaction::parse_text("2026-04-01;salary;income;120000").unwrap();
        assert_eq!(
            t,
            Transaction::new(
                chrono::NaiveDate::parse_from_str("2026-04-01", "%Y-%m-%d").unwrap(),
                TransactionKind::Income,
                Money::new(120000),
                "salary",
            )
        )
    }

    #[test]
    fn test_cmp_equal() {
        let a = Transaction::new(
            chrono::NaiveDate::parse_from_str("2026-04-01", "%Y-%m-%d").unwrap(),
            TransactionKind::Income,
            Money::new(120000),
            "salary",
        );
        let b = Transaction::new(
            chrono::NaiveDate::parse_from_str("2026-04-01", "%Y-%m-%d").unwrap(),
            TransactionKind::Income,
            Money::new(120000),
            "salary",
        );

        assert!(a.cmp(b).is_none());
    }

    #[test]
    fn test_cmp_reports_differing_fields() {
        let a = Transaction::new(
            chrono::NaiveDate::parse_from_str("2026-04-01", "%Y-%m-%d").unwrap(),
            TransactionKind::Income,
            Money::new(120000),
            "salary",
        );
        let b = Transaction::new(
            chrono::NaiveDate::parse_from_str("2026-04-02", "%Y-%m-%d").unwrap(),
            TransactionKind::Expence,
            Money::new(40000),
            "rent",
        );

        let differences = a.cmp(b).unwrap();
        let text: Vec<String> = differences.iter().map(|d| d.to_string()).collect();

        assert_eq!(differences.len(), 4);
        assert_eq!(
            text,
            vec![
                "date: 2026-04-01 != 2026-04-02",
                "kind: income != expense",
                "amount: 120000 != 40000",
                "category: salary != rent",
            ]
        );
    }

    #[test]
    fn test_parse_csv_failed_parse_amount() {
        let err = Transaction::parse_csv("2026-04-01,salary,income,120a00").unwrap_err();

        assert!(matches!(
            err,
            Error::Parse {
                field: Field::Amount,
                ..
            }
        ))
    }

    #[test]
    fn test_parse_csv_invalid_format() {
        let err = Transaction::parse_csv("2026-04-01salaryincome,120000").unwrap_err();
        assert!(matches!(err, Error::InvalidSplit { got: _, want: _ }))
    }

    #[test]
    fn test_parse_csv_failed_parse_date() {
        let err = Transaction::parse_csv("2----026-04-01,salary,income,120000").unwrap_err();

        assert!(matches!(
            err,
            Error::Parse {
                field: Field::Date,
                ..
            }
        ))
    }

    #[test]
    fn test_parse_txt_invalid_format() {
        let err = Transaction::parse_text("2026-04-01;salary;;;;income;120000").unwrap_err();
        assert!(matches!(err, Error::InvalidSplit { got: _, want: _ }))
    }
}
