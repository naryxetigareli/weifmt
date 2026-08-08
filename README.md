# weifmt

weifmt formats wei amounts as exact ether strings. Wei is the smallest ether unit, so the tool works with whole numbers and never uses floating point.

## Quick start

cargo run -- 1234500000000000000
1.2345

You can also pass several values:

cargo run -- 0 1 250000000000000000
0
0.000000000000000001
0.25

## Flags

| Flag | What it does |
| --- | --- |
| `--csv` | Print a `wei,ether` header and one CSV row per value. |
| `-h`, `--help` | Show usage and exit. |
| `--version` | Print the crate version and exit. |
| no value arguments | Read values from stdin, one per line. |

Blank lines and lines starting with `#` are skipped when reading stdin. Unknown options exit with status 1.

## CSV export

CSV mode is useful for spreadsheets and small exports. Values come from arguments or stdin:

cargo run -- --csv <<'EOF'
1000000000000000000
250000000000000000
EOF
wei,ether
1000000000000000000,1
250000000000000000,0.25

The output has no quotes and no thousands separators. The first column is always the original wei integer.

## Output rules

- `0` wei prints as `0`.
- Whole ether values print without a decimal point.
- Fractional values keep up to 18 decimal places and drop trailing zeroes.
- `1` wei prints as `0.000000000000000001`.
- Negative values are rejected because wei is unsigned.
- Invalid wei input prints a message on stderr and exits with status 1.

## How the formatting works

The crate divides wei by 10^18 to get the whole ether part and keeps the remainder as an 18-digit fraction. It trims only trailing zeroes, so `1.2300` becomes `1.23` while `0.000000000000000001` stays complete.

There is no `f64` conversion anywhere, which avoids rounding surprises in CSV exports.

## Tests

cargo test
