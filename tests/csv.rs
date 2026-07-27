#[path = "../src/wei.rs"]
mod wei;

use wei::{format_csv_line, CSV_HEADER};

#[test]
fn exposes_csv_header() {
    assert_eq!(CSV_HEADER, "wei,ether");
}

#[test]
fn builds_csv_rows_without_quotes() {
    assert_eq!(
        format_csv_line(1_234_500_000_000_000_000),
        "1234500000000000000,1.2345"
    );
    assert_eq!(format_csv_line(0), "0,0");
}
