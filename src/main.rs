use std::ffi::OsStr;
use std::io::{self};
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
            eprintln!("ошибка: {e}");
            ExitCode::FAILURE
        }
    }
}

fn convert(args: &[String]) -> Result<()> {
    if args.len() == 1 {
        println!(
            "usage:
convert /path/to/source/file TYPE

TYPE: csv, bin, txt
"
        );
        return Ok(());
    }

    if args.len() != 3 {
        return Err(InvalidSize(args.len() as i64));
    }
    let source_path = std::path::Path::new(args[1].as_str());
    let source_name = source_path
        .file_name()
        .and_then(OsStr::to_str)
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{}: no file name", source_path.display()),
            )
        })?;
    let source_type = source_path
        .extension()
        .and_then(OsStr::to_str)
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{}: no file extension", source_path.display()),
            )
        })?;

    let source = fs::File::open(source_path)?;
    let source_format = Format::from_str(source_type)?;

    let out_type = args[2].clone();
    let out_path = format!("{}_converted.{}", source_name, out_type);
    let output = fs::File::create(out_path).unwrap();
    let out_format = Format::from_str(&out_type[..])?;

    let any_reader = AnyReader::new(BufReader::new(source), source_format);
    let mut any_writer = AnyWriter::new(output, out_format);

    for tx in any_reader {
        any_writer.write_tx(&tx?)?;
    }

    Ok(())
}
