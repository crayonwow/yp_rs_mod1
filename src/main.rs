use std::{
    env,
    fs::{self},
    io::BufReader,
};

use module1::{
    format::{AnyReader, AnyWriter, Format},
    types::TXWriter,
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

    let out_type = args[2].clone();
    let out_path = format!("{}_converted.{}", source_name, out_type);
    let output = fs::File::create(out_path).unwrap();

    let any_reader = match AnyReader::new(BufReader::new(source), Format::from(source_type)) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("{e}");
            return;
        }
    };
    let mut any_writer = match AnyWriter::new(output, Format::from(&out_type[..])) {
        Ok(w) => w,
        Err(e) => {
            eprintln!("{e}");
            return;
        }
    };

    any_reader
        .filter(|res| res.is_ok())
        .map(|tx| tx.unwrap())
        .map(|tx| any_writer.write_tx(&tx))
        .filter(|res| res.is_err())
        .map(|r| r.unwrap_err())
        .for_each(|e| println!("{e}"));
}
