use std::error::Error;

use csv::ReaderBuilder;

pub enum Value {
    String(String),
    Number(f64),
}

pub struct Data {
    pub rows: Vec<Vec<Value>>,
    pub max_lengths: Vec<usize>,
    pub max_values: Vec<f64>,
    pub min_values: Vec<f64>,
}

pub fn process_file(
    data_source: Box<dyn std::io::Read>,
) -> std::result::Result<Data, Box<dyn Error>> {
    let mut reader = ReaderBuilder::new()
        .has_headers(false)
        .from_reader(data_source);
    // first row really, might not be headers
    let headers = reader
        .headers()?
        .into_iter()
        .map(|x| x.to_string())
        .collect::<Vec<_>>();
    let cols = headers.len();
    let mut max_lengths = headers.iter().map(|x| x.len()).collect::<Vec<_>>();
    let mut max_values = (0usize..cols).map(|_x| f64::NAN).collect::<Vec<_>>();
    let mut min_values = (0usize..cols).map(|_x| f64::NAN).collect::<Vec<_>>();
    let mut rows: Vec<Vec<Value>> = Vec::new();
    for result in reader.records() {
        let record = result?;
        let mut parsed_row: Vec<Value> = Vec::with_capacity(cols);
        for (i, value) in record.iter().enumerate() {
            let entry_len = value.len();
            if entry_len > max_lengths[i] {
                max_lengths[i] = entry_len;
            }
            match value.parse::<f64>() {
                Ok(n) => {
                    if max_values[i].is_nan() || n > max_values[i] {
                        max_values[i] = n;
                    }
                    if min_values[i].is_nan() || n < min_values[i] {
                        min_values[i] = n;
                    }
                    parsed_row.push(Value::Number(n))
                }
                Err(_e) => parsed_row.push(Value::String(value.to_string())),
            }
        }
        assert_eq!(parsed_row.len(), cols, "Bad length of row");
        rows.push(parsed_row);
    }
    let data = Data {
        rows: rows,
        max_lengths: max_lengths,
        min_values: min_values,
        max_values: max_values,
    };
    Ok(data)
}
