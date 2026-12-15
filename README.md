# heatmap

Simple command line utility to display CSV file as a heatmap.

```bash
CSV to heatmap

Usage: heatmap [OPTIONS]

Options:
  -f, --file <FILE>    File path (default: STDIN)
      --headers        Headers present? (default: false)
  -v, --values         Show values? (default: false)
  -m, --mode <MODE>    Min/Max column-wise or global? [default: column] [possible values: column, global]
  -c, --color <COLOR>  color scheme [default: YELLOW_ORANGE_RED]
  -h, --help           Print help
  -V, --version        Print version

Source: https://github.com/ppatrzyk/heatmap
```

## Example

Heatmap works best with combination with other tools that summarize data for display.

Example using with _DuckDB_ on [Iris dataset](https://archive.ics.uci.edu/dataset/53/iris):

```bash
wget https://archive.ics.uci.edu/static/public/53/iris.zip
unzip iris.zip iris.data

./duckdb -csv -c "
    SELECT 
        class,
        round(avg(sepal_length), 2) as avg_sepal_length,
        round(avg(sepal_width), 2) as avg_sepal_width,
        round(avg(petal_length), 2) as avg_petal_length,
        round(avg(petal_width), 2) as avg_avg_petal_width
    FROM read_csv('./iris.data', names=['sepal_length','sepal_width','petal_length','petal_width','class'])
    GROUP BY class;" \
| ./heatmap --headers --values --mode global --color GREENS
```

![screenshot](screenshot.png)
