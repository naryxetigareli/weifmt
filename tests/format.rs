#[path = "../src/wei.rs"]
mod wei;

use wei::{format_wei, parse_ether, ParseError, WEI_PER_ETHER};

#[test]
fn formats_zero_and_whole_ether() {
    assert_eq!(format_wei(0), "0");
    assert_eq!(format_wei(WEI_PER_ETHER), "1");
    assert_eq!(format_wei(12 * WEI_PER_ETHER), "12");
}

#[test]
fn trims_fraction_trailing_zeroes() {
    assert_eq!(format_wei(1_234_500_000_000_000_000), "1.2345");
    assert_eq!(format_wei(250_000_000_000_000_000), "0.25");
}

#[test]
fn keeps_the_smallest_unit() {
    assert_eq!(format_wei(1), "0.000000000000000001");
}

#[test]
fn parses_decimal_ether_without_floats() {
    assert_eq!(parse_ether("1.2345"), Ok(1_234_500_000_000_000_000));
    assert_eq!(parse_ether(".5"), Ok(500_000_000_000_000_000));
    assert_eq!(parse_ether("12"), Ok(12 * WEI_PER_ETHER));
}

#[test]
fn parses_smallest_unit_back() {
    assert_eq!(parse_ether("0.000000000000000001"), Ok(1));
}

#[test]
fn rejects_bad_decimal_input() {
    assert_eq!(parse_ether(""), Err(ParseError::Empty));
    assert_eq!(parse_ether("1.2.3"), Err(ParseError::InvalidCharacter));
    assert_eq!(parse_ether("1."), Err(ParseError::InvalidCharacter));
    assert_eq!(
        parse_ether("0.1234567890123456789"),
        Err(ParseError::TooManyDecimals)
    );
}

#[test]
fn rejects_overflow() {
    assert_eq!(
        parse_ether("340282366920938463464"),
        Err(ParseError::Overflow)
    );
}
