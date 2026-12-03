use crate::parser;

use std::io::{stdout, Result};

use crossterm::{
    style::{Color, Print, ResetColor, SetBackgroundColor},
    ExecutableCommand,
};

fn color_scale(val: f64, min_val: f64, max_val: f64) -> Color {
    let scale = colorous::YELLOW_ORANGE_RED;
    let range = max_val - min_val;
    let normalized_val = match range {
        0.0 => 0.5,
        _ => (val - min_val) / range
    };
    let color = scale.eval_continuous(normalized_val);
    Color::Rgb {
        r: color.r,
        g: color.g,
        b: color.b,
    }
}

fn fixed_width(val: String, len: usize) -> String {
    let str_len = val.len();
    let whitespace = (0..(len - str_len)).map(|_| " ").collect::<String>();
    let mut formatted_str = " ".to_string();
    formatted_str.push_str(&val);
    formatted_str.push_str(&whitespace);
    formatted_str.push_str(" ");
    formatted_str
}

fn format_cell(val: &parser::Value, len: usize, min_val: f64, max_val: f64) -> (String, Color) {
    match val {
        parser::Value::String(val) => (fixed_width(val.to_string(), len), Color::Reset),
        parser::Value::Number(val) => (
            fixed_width(val.to_string(), len),
            color_scale(*val, min_val, max_val),
        ),
    }
}

pub fn output_data(data: parser::CSVData) -> Result<()> {
    for row in data.rows.iter() {
        stdout().execute(Print("|"))?;
        for (i, val) in row.iter().enumerate() {
            let (val_str, color) = format_cell(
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
