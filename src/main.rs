mod formatter;
mod parser;

use clap::Parser;
use std::{
    fs::File,
    io::{stdin, Result},
};

#[derive(Parser, Debug)]
#[clap(author, version, about, long_about = None)]
struct Args {
    /// File path (if missing, reads from STDIN)
    #[arg(short, long, value_name = "FILE")]
    file: Option<String>,
}

fn main() -> Result<()> {
    let args = Args::parse();

    if let Some(file) = args.file.as_deref() {
        println!("Value for name: {file}");
    }

    let data_source: Box<dyn std::io::Read> = match args.file {
        Some(file_path) => Box::new(File::open(file_path)?),
        None => Box::new(stdin()),
    };

    match parser::process_file(data_source) {
        Err(reason) => {
            println!("Error {}", reason);
            Ok(())
        }
        Ok(data) => {
            let _ = formatter::output_data(data);
            Ok(())
        }
    }
}
