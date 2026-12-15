use crate::parser;

use std::io::{stdout, Result};

use colorous::Gradient;
use crossterm::{
    style::{Color, Print, ResetColor, SetBackgroundColor, SetForegroundColor},
    ExecutableCommand,
};
use phf::phf_map;

static GRADIENTS: phf::Map<&'static str, Gradient> = phf_map! {
    "TURBO" => colorous::TURBO,
    "VIRIDIS" => colorous::VIRIDIS,
    "INFERNO" => colorous::INFERNO,
    "MAGMA" => colorous::MAGMA,
    "PLASMA" => colorous::PLASMA,
    "CIVIDIS" => colorous::CIVIDIS,
    "WARM" => colorous::WARM,
    "COOL" => colorous::COOL,
    "CUBEHELIX" => colorous::CUBEHELIX,
    "BLUE_GREEN" => colorous::BLUE_GREEN,
    "BLUE_PURPLE" => colorous::BLUE_PURPLE,
    "GREEN_BLUE" => colorous::GREEN_BLUE,
    "ORANGE_RED" => colorous::ORANGE_RED,
    "PURPLE_BLUE_GREEN" => colorous::PURPLE_BLUE_GREEN,
    "PURPLE_BLUE" => colorous::PURPLE_BLUE,
    "PURPLE_RED" => colorous::PURPLE_RED,
    "RED_PURPLE" => colorous::RED_PURPLE,
    "YELLOW_GREEN_BLUE" => colorous::YELLOW_GREEN_BLUE,
    "YELLOW_GREEN" => colorous::YELLOW_GREEN,
    "YELLOW_ORANGE_BROWN" => colorous::YELLOW_ORANGE_BROWN,
    "YELLOW_ORANGE_RED" => colorous::YELLOW_ORANGE_RED,
    "BLUES" => colorous::BLUES,
    "GREENS" => colorous::GREENS,
    "GREYS" => colorous::GREYS,
    "ORANGES" => colorous::ORANGES,
    "PURPLES" => colorous::PURPLES,
    "REDS" => colorous::REDS,
    "BROWN_GREEN" => colorous::BROWN_GREEN,
    "PURPLE_GREEN" => colorous::PURPLE_GREEN,
    "PINK_GREEN" => colorous::PINK_GREEN,
    "PURPLE_ORANGE" => colorous::PURPLE_ORANGE,
    "RED_BLUE" => colorous::RED_BLUE,
    "RED_GREY" => colorous::RED_GREY,
    "RED_YELLOW_BLUE" => colorous::RED_YELLOW_BLUE,
    "RED_YELLOW_GREEN" => colorous::RED_YELLOW_GREEN,
    "SPECTRAL" => colorous::SPECTRAL,
    "RAINBOW" => colorous::RAINBOW,
    "SINEBOW" => colorous::SINEBOW,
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

fn color_scale(val: f64, min_val: f64, max_val: f64, color_scheme: &str) -> (Color, Color) {
    let scale = GRADIENTS.get(&color_scheme.to_uppercase()).expect("missing gradient");
    let normalized_val = normalize_value(val, min_val, max_val);
    let color = scale.eval_continuous(normalized_val);
    let background_color = Color::Rgb {
        r: color.r,
        g: color.g,
        b: color.b,
    };
    let gray =
        (255 - (299 * color.r as u32 + 587 * color.g as u32 + 114 * color.b as u32) / 1000) as u8;
    let font_color = Color::Rgb {
        r: gray,
        g: gray,
        b: gray,
    };
    (background_color, font_color)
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
    color_scheme: &str,
) -> (String, Color, Color) {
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
    let (background_color, font_color) = if include_color {
        match val {
            parser::Value::String(_val) => (Color::Reset, Color::Reset),
            parser::Value::Number(val) => color_scale(*val, min_val, max_val, color_scheme),
        }
    } else {
        (Color::Reset, Color::Reset)
    };
    (text, background_color, font_color)
}

pub fn output_data(
    data: parser::Data,
    has_headers: bool,
    include_text: bool,
    global_mode: bool,
    color_scheme: &str,
) -> Result<()> {
    let global_min_value = data
        .min_values
        .iter()
        .copied()
        .filter(|x| !x.is_nan())
        .reduce(f64::min)
        .unwrap_or(f64::NEG_INFINITY);
    let global_max_value = data
        .max_values
        .iter()
        .copied()
        .filter(|x| !x.is_nan())
        .reduce(f64::max)
        .unwrap_or(f64::INFINITY);
    for (index, row) in data.rows.iter().enumerate() {
        let include_color = !(has_headers && index == 0);
        stdout().execute(Print("|"))?;
        for (i, val) in row.iter().enumerate() {
            let (min_value, max_value) = match global_mode {
                true => (global_min_value, global_max_value),
                false => (data.min_values[i], data.max_values[i]),
            };
            let (val_str, background_color, font_color) = format_cell(
                val,
                data.max_lengths[i],
                min_value,
                max_value,
                include_color,
                include_text,
                color_scheme,
            );
            stdout()
                .execute(SetBackgroundColor(background_color))?
                .execute(SetForegroundColor(font_color))?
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
