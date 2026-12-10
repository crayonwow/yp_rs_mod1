use std::fmt::Display;
use std::process::ExitCode;
use std::{
    env,
    fs::{self},
    io::BufReader,
};

use module1::{AnyReader, Difference, Format, Result};

// converter
fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();

    if args.len() == 1 {
        println!(
            "usage:
compare file_a file_b
"
        );
        return ExitCode::SUCCESS;
    }

    if args.len() != 3 {
        eprintln!("invalid number of arguments");
        return ExitCode::FAILURE;
    }

    match compare(&args[1][..], &args[2][..]) {
        Ok(d) => {
            println!("{d}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("fail: {e}");
            ExitCode::FAILURE
        }
    }
}

enum Desicion {
    Truncated {
        side: String,
        position: usize,
    },
    NotEqual {
        position: usize,
        differences: Vec<Difference>,
    },
    Equal,
}

impl Display for Desicion {
    fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Desicion::Truncated { side, position } => {
                write!(fmt, "transaction {position}: {side} has fewer transactions")
            }
            Desicion::NotEqual {
                position,
                differences,
            } => {
                write!(fmt, "transaction {position} differs")?;
                for difference in differences {
                    write!(fmt, "\n{difference}")?;
                }
                Ok(())
            }
            Desicion::Equal => write!(fmt, "transactions are equal"),
        }
    }
}

fn compare(arg1: &str, arg2: &str) -> Result<Desicion> {
    let a_path = std::path::Path::new(arg1);
    let a = fs::File::open(a_path)?;
    let a_format = Format::from_path(a_path)?;

    let b_path = std::path::Path::new(arg2);
    let b = fs::File::open(b_path)?;
    let b_format = Format::from_path(b_path)?;

    let mut reader_a = AnyReader::new(BufReader::new(a), a_format);
    let mut reader_b = AnyReader::new(BufReader::new(b), b_format);

    let mut position = 0;
    loop {
        position += 1;

        match (reader_a.next(), reader_b.next()) {
            (None, None) => return Ok(Desicion::Equal),
            (None, Some(_)) => {
                return Ok(Desicion::Truncated {
                    side: "a".to_string(),
                    position,
                });
            }
            (Some(_), None) => {
                return Ok(Desicion::Truncated {
                    side: "b".to_string(),
                    position,
                });
            }
            (Some(tx_a_res), Some(tx_b_res)) => {
                let tx_a = tx_a_res?;
                let tx_b = tx_b_res?;
                match tx_a.cmp(tx_b) {
                    Some(differences) => {
                        return Ok(Desicion::NotEqual {
                            position,
                            differences,
                        });
                    }
                    None => continue,
                }
            }
        }
    }
}

#[cfg(test)]
mod test {
    use super::Desicion;
    use module1::{Difference, Money};

    #[test]
    fn truncated_message_reports_position_and_side() {
        let decision = Desicion::Truncated {
            side: "a".to_string(),
            position: 3,
        };

        assert_eq!(
            decision.to_string(),
            "transaction 3: a has fewer transactions"
        );
    }

    #[test]
    fn not_equal_message_reports_position_and_fields() {
        let decision = Desicion::NotEqual {
            position: 2,
            differences: vec![Difference::Amount(Money::new(120000), Money::new(40000))],
        };

        assert_eq!(
            decision.to_string(),
            "transaction 2 differs\namount: 120000 != 40000"
        );
    }
}
