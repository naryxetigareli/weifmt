use std::fmt;

pub const WEI_PER_ETHER: u128 = 1_000_000_000_000_000_000;
pub const DECIMALS: u32 = 18;
pub const CSV_HEADER: &str = "wei,ether";

#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    Empty,
    InvalidCharacter,
    TooManyDecimals,
    Overflow,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            ParseError::Empty => "value is empty",
            ParseError::InvalidCharacter => "value contains a non-digit or extra dot",
            ParseError::TooManyDecimals => "value has more than 18 decimal places",
            ParseError::Overflow => "value does not fit in u128 wei",
        };
        f.write_str(message)
    }
}

impl std::error::Error for ParseError {}

pub fn format_wei(wei: u128) -> String {
    let whole = wei / WEI_PER_ETHER;
    let fraction = wei % WEI_PER_ETHER;
    if fraction == 0 {
        return whole.to_string();
    }
    let mut digits = format!("{:018}", fraction);
    while digits.ends_with('0') {
        digits.pop();
    }
    format!("{whole}.{digits}")
}

pub fn format_csv_line(wei: u128) -> String {
    format!("{wei},{}", format_wei(wei))
}

pub fn parse_ether(input: &str) -> Result<u128, ParseError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(ParseError::Empty);
    }
    let dot_count = trimmed.bytes().filter(|byte| *byte == b'.').count();
    if dot_count > 1 {
        return Err(ParseError::InvalidCharacter);
    }
    let (whole_text, fraction_text) = match trimmed.split_once('.') {
        Some((whole, fraction)) => {
            if fraction.is_empty() {
                return Err(ParseError::InvalidCharacter);
            }
            (whole, Some(fraction))
        }
        None => (trimmed, None),
    };
    let whole = parse_digits(whole_text, true)?;
    let fraction = match fraction_text {
        Some(text) => {
            if text.len() > DECIMALS as usize {
                return Err(ParseError::TooManyDecimals);
            }
            let value = parse_digits(text, false)?;
            let mut scaled = value;
            for _ in 0..(DECIMALS as usize - text.len()) {
                scaled = scaled.checked_mul(10).ok_or(ParseError::Overflow)?;
            }
            scaled
        }
        None => 0,
    };
    whole
        .checked_mul(WEI_PER_ETHER)
        .and_then(|base| base.checked_add(fraction))
        .ok_or(ParseError::Overflow)
}

fn parse_digits(text: &str, allow_empty: bool) -> Result<u128, ParseError> {
    if text.is_empty() {
        return if allow_empty {
            Ok(0)
        } else {
            Err(ParseError::InvalidCharacter)
        };
    }
    let mut value = 0u128;
    for byte in text.bytes() {
        if !byte.is_ascii_digit() {
            return Err(ParseError::InvalidCharacter);
        }
        value = value
            .checked_mul(10)
            .and_then(|current| current.checked_add((byte - b'0') as u128))
            .ok_or(ParseError::Overflow)?;
    }
    Ok(value)
}
