mod formatter;
mod parser;

use clap::{Parser, ValueEnum};
use std::{
    fs::File,
    io::{stdin, Result},
};

#[derive(Clone, Debug, PartialEq, ValueEnum)]
enum Mode {
    #[value(name = "column")]
    Column,
    #[value(name = "global")]
    Global,
}

#[derive(Parser, Debug)]
#[clap(author, version, about="CSV to heatmap", long_about = None, after_help = "Source: https://github.com/ppatrzyk/heatmap")]
struct Args {
    /// File path (default: STDIN)
    #[arg(short, long, value_name = "FILE")]
    file: Option<String>,

    /// Headers present? (default: false)
    #[arg(long, default_value_t = false)]
    headers: bool,

    /// Show values? (default: false)
    #[arg(short, long, default_value_t = false)]
    values: bool,

    /// Min/Max column-wise or global?
    #[arg(short, long, value_enum, default_value = "column")]
    mode: Mode,

    /// color scheme
    #[arg(short, long, default_value = "YELLOW_ORANGE_RED")]
    color: String,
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
            let global_mode = args.mode == Mode::Global;
            let _ =
                formatter::output_data(data, args.headers, args.values, global_mode, &args.color);
            Ok(())
        }
    }
}
