use std::io::{stdin, stdout};
use std::process::ExitCode;
use std::{
    env,
    fs::{self},
    io::BufReader,
};

use module1::Error::InvalidSize;
use module1::{
    format::{AnyReader, AnyWriter, Format},
    types::Result,
    types::TxWriter,
};

// converter
fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    match convert(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn convert(args: &[String]) -> Result<()> {
    match args.len() {
        1 => {
            println!(
                "usage:
convert /path/to/source/file TYPE_IN TYPE_OUT
echo source | convert TYPE_IN TYPE_OUT

TYPE_IN/TYPE_OUT: csv, bin, txt
"
            );
            Ok(())
        }
        3 => {
            let source = stdin();
            let source_format = Format::from_str(&args[1])?;

            let output = stdout();
            let out_format = Format::from_str(&args[2])?;

            let any_reader = AnyReader::new(BufReader::new(source), source_format);
            let mut any_writer = AnyWriter::new(output, out_format);

            for tx in any_reader {
                any_writer.write_tx(&tx?)?;
            }

            Ok(())
        }
        4 => {
            let source_path = std::path::Path::new(&args[1]);
            let source = fs::File::open(source_path)?;
            let source_format = Format::from_str(&args[2])?;

            let output = stdout();
            let out_format = Format::from_str(&args[3])?;

            let any_reader = AnyReader::new(BufReader::new(source), source_format);
            let mut any_writer = AnyWriter::new(output, out_format);

            for tx in any_reader {
                any_writer.write_tx(&tx?)?;
            }

            Ok(())
        }
        n => Err(InvalidSize(n as i64)),
    }
}
