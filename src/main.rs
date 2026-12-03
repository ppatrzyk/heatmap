mod formatter;
mod parser;

use clap::Parser;
use std::{
    error::Error,
    io::{stdout, Result},
};

#[derive(Parser, Debug)]
#[clap(author, version, about, long_about = None)]
struct Args {
    #[clap()]
    file: String,
}

fn main() -> Result<()> {
    let args = Args::parse();

    match parser::process_file(&args.file) {
        Err(reason) => {
            println!("Error reading {}: {}", &args.file, reason);
            Ok(())
        }
        Ok(data) => {
            let _ = formatter::output_data(data);
            Ok(())
        }
    }
}
