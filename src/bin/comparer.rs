use std::fmt::Display;
use std::process::ExitCode;
use std::{
    env,
    fs::{self},
    io::BufReader,
};

use module1::{
    format::{AnyReader, Format},
    types::Result,
};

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
    Truncated(String),
    NotEqual(String),
    Equal,
}

impl Display for Desicion {
    fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Desicion::Truncated(f) => write!(fmt, "{f} have less transactions"),
            Desicion::NotEqual(n) => write!(fmt, "{n}'th transactions not equal"),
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

    let mut i = 0;
    loop {
        i += 1;

        match (reader_a.next(), reader_b.next()) {
            (None, None) => return Ok(Desicion::Equal),
            (None, Some(_)) => return Ok(Desicion::Truncated("a".to_string())),
            (Some(_), None) => return Ok(Desicion::Truncated("b".to_string())),
            (Some(tx_a_res), Some(tx_b_res)) => {
                let tx_a = tx_a_res?;
                let tx_b = tx_b_res?;
                match tx_a.cmp(tx_b) {
                    Some(d) => {
                        let col: Vec<String> = d.iter().map(|des| des.to_string()).collect();

                        let mut txt = format!("{i}'th transaction:\n");
                        txt.push_str(col.join("\n").as_str());
                        return Ok(Desicion::NotEqual(txt));
                    }
                    None => continue,
                }
            }
        }
    }
}
