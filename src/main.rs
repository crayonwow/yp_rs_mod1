use std::{
    env,
    fs::{self},
    io::BufReader,
};

use module1::format::{AnyReader, AnyWriter, Format};

// converter
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        eprintln!("invalid args");
        return;
    }

    let source_path = args[1].as_str();
    let source_type = source_path.split(".").next().unwrap();

    let out_type = args[2].clone();
    let out_path = format!("{}_converted.{}", source_type, out_type);

    let source = fs::File::open(source_path).unwrap();
    let output = fs::File::create(out_path).unwrap();

    let buf_reader = BufReader::new(source);

    let any_reader = AnyReader::new(buf_reader, Format::from(source_type))?;
    let any_writer = AnyWriter::new(output, Format::from(&out_type[..]))?;

    // any_reader.iter().for_each(|tx| any_writer.wr);
}
