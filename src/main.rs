mod formatter;
mod parser;

use clap::Parser;
use crossterm::{
    style::{Color, Print, ResetColor, SetBackgroundColor},
    ExecutableCommand,
};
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
            for row in data.rows.iter() {
                stdout().execute(Print("|"))?;
                for (i, val) in row.iter().enumerate() {
                    let (val_str, color) = formatter::format_cell(
                        val,
                        data.max_lengths[i],
                        data.min_values[i],
                        data.max_values[i],
                    );
                    stdout()
                        .execute(SetBackgroundColor(color))?
                        .execute(Print(val_str))?
                        .execute(ResetColor)?
                        .execute(Print("|"))?;
                }
                stdout().execute(Print("\n"))?;
            }
            Ok(())
        }
    }
}
