use crate::parser;

use std::io::{stdout, Result};

use crossterm::{
    style::{Color, Print, ResetColor, SetBackgroundColor},
    ExecutableCommand,
};

fn normalize_value(val: f64, min_val: f64, max_val: f64) -> f64 {
    if val < min_val || val > max_val {
        panic!("bad value")
    }
    let range = max_val - min_val;
    let normalized_val = match range {
        0.0 => 0.5,
        _ => (val - min_val) / range,
    };
    normalized_val
}

fn color_scale(val: f64, min_val: f64, max_val: f64) -> Color {
    let scale = colorous::YELLOW_ORANGE_RED;
    let normalized_val = normalize_value(val, min_val, max_val);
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

fn format_cell(
    val: &parser::Value,
    len: usize,
    min_val: f64,
    max_val: f64,
    include_color: bool,
    include_text: bool,
) -> (String, Color) {
    let text = match val {
        parser::Value::String(val) => fixed_width(val.to_string(), len),
        parser::Value::Number(val) => {
            if include_text {
                fixed_width(val.to_string(), len)
            } else {
                fixed_width("".to_string(), len)
            }
        }
    };
    let color = if include_color {
        match val {
            parser::Value::String(_val) => Color::Reset,
            parser::Value::Number(val) => color_scale(*val, min_val, max_val),
        }
    } else {
        Color::Reset
    };
    (text, color)
}

pub fn output_data(data: parser::CSVData, has_headers: bool, include_text: bool) -> Result<()> {
    for (index, row) in data.rows.iter().enumerate() {
        let include_color = !(has_headers && index == 0);
        stdout().execute(Print("|"))?;
        for (i, val) in row.iter().enumerate() {
            let (val_str, color) = format_cell(
                val,
                data.max_lengths[i],
                data.min_values[i],
                data.max_values[i],
                include_color,
                include_text,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fixed_width() {
        assert_eq!(fixed_width("test".to_string(), 5), " test  ");
    }

    #[test]
    fn test_normalize_value() {
        assert_eq!(normalize_value(42.0, 0.0, 100.0), 0.42);
        assert_eq!(normalize_value(42.0, 42.0, 42.0), 0.5);
    }

    #[test]
    #[should_panic(expected = "bad value")]
    fn test_normalize_value_panic() {
        normalize_value(42.0, 50.0, 100.0);
    }
}
