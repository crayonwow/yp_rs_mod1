use module1::Result;
use module1::format::{AnyReader, Format};
use std::{env, fs::File, io::BufReader};

// converter
fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() == 1 {
        eprintln!(
            "usage:
compare file_a file_b
"
        );
        return;
    }

    if args.len() != 3 {
        eprintln!("invalid number of arguments");
        return;
    }

    compare(&args[1][..], &args[2][..]);
}

fn compare(arg1: &str, arg2: &str) {
    let path_a = std::path::Path::new(arg1);
    let type_a = match path_a.extension() {
        Some(p) => p.to_str().unwrap(),
        None => {
            eprintln!("no a file extension");
            return;
        }
    };
    let a = File::open(path_a).unwrap();
    let format_a = match Format::from_str(type_a) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("{e}");
            return;
        }
    };

    let path_b = std::path::Path::new(arg2);
    let type_b = match path_b.extension() {
        Some(p) => p.to_str().unwrap(),
        None => {
            eprintln!("no b file extension");
            return;
        }
    };
    let b = File::open(path_b).unwrap();
    let format_b = match Format::from_str(type_b) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("{e}");
            return;
        }
    };

    let mut reader_a = AnyReader::new(BufReader::new(a), format_a);
    let mut reader_b = AnyReader::new(BufReader::new(b), format_b);

    let mut i = 0;
    while true {
        i += 1;
        let tx_a_opt = reader_a.next();
        let tx_b_opt = reader_b.next();

        if tx_a_opt.is_none() && tx_b_opt.is_none() {
            break;
        }

        if tx_a_opt.is_none() {
            eprintln!("a transactions less than b");
            break;
        }
        if tx_b_opt.is_none() {
            eprintln!("b transactions less than a");
            break;
        }

        let tx_a_res = tx_a_opt.unwrap();
        let tx_b_res = tx_b_opt.unwrap();

        if tx_a_res.is_err() || tx_b_res.is_err() {
            eprintln!("{i}'th transaction missmatch");
            break;
        }

        let tx_a = tx_a_res.unwrap();
        let tx_b = tx_b_res.unwrap();

        if tx_a != tx_b {
            eprintln!("{i}'th transaction missmatch");
            break;
        }
    }
    println!("transactions are equal")
}

#[cfg(test)]
mod test {

    use crate::compare;

    #[test]
    fn test_compare() {
        compare(
            "/home/s1kai/rust/yandex/module1/assets/a_cmp3.csv",
            "/home/s1kai/rust/yandex/module1/assets/b_cmp3.txt",
        );
    }
}
