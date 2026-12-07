use std::{
    env,
    fs::{self},
    io::BufReader,
};

use module1::{
    format::{AnyReader, AnyWriter, Format},
    types::TxWriter,
};

// converter
fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() == 1 {
        eprintln!(
            "usage:
convert /path/to/source/file TYPE

TYPE: csv, bin, txt
"
        );
        return;
    }

    if args.len() != 3 {
        eprintln!("invalid number of arguments");
        return;
    }

    let source_path = std::path::Path::new(args[1].as_str());
    let source_name = source_path.file_name().unwrap().to_str().unwrap();
    let source_type = match source_path.extension() {
        Some(p) => p.to_str().unwrap(),
        None => {
            eprintln!("no source file extension");
            return;
        }
    };
    let source = fs::File::open(source_path).unwrap();
    let source_format = match Format::from_str(source_type) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("{e}");
            return;
        }
    };

    let out_type = args[2].clone();
    let out_path = format!("{}_converted.{}", source_name, out_type);
    let output = fs::File::create(out_path).unwrap();
    let out_format = match Format::from_str(&out_type[..]) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("{e}");
            return;
        }
    };

    let any_reader = AnyReader::new(BufReader::new(source), source_format);
    let mut any_writer = AnyWriter::new(output, out_format);

    any_reader
        .filter(|res| res.is_ok())
        .map(|tx| tx.unwrap())
        .map(|tx| any_writer.write_tx(&tx))
        .filter(|res| res.is_err())
        .map(|r| r.unwrap_err())
        .for_each(|e| println!("{e}"));
}
