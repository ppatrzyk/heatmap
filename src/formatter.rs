use crate::parser;

use crossterm::{
    style::{Color, Print, ResetColor, SetBackgroundColor},
    ExecutableCommand,
};

fn color_scale(val: f64, min_val: f64, max_val: f64) -> Color {
    // TODO guard against min==max
    let scale = colorous::YELLOW_ORANGE_RED;
    let normalized_val = (val - min_val) / (max_val - min_val);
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

pub fn format_cell(val: &parser::Value, len: usize, min_val: f64, max_val: f64) -> (String, Color) {
    match val {
        parser::Value::String(val) => (fixed_width(val.to_string(), len), Color::Reset),
        parser::Value::Number(val) => (
            fixed_width(val.to_string(), len),
            color_scale(*val, min_val, max_val),
        ),
    }
}
