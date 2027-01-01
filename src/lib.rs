pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

/// Errors returned by [`parse_percent`].
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum PercentError {
    /// The text is not a whole number.
    #[error("not a whole number")]
    NotANumber,
    /// The number is greater than 100.
    #[error("percentage over 100")]
    OutOfRange,
}

/// Parses a percentage from text, such as `"42"` or `"42%"`.
///
/// Surrounding whitespace is ignored, and the value must be a whole number
/// from 0 to 100.
pub fn parse_percent(text: &str) -> Result<u8, PercentError> {
    let text = text.trim();
    let digits = text.strip_suffix('%').unwrap_or(text);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(PercentError::NotANumber);
    }
    match digits.parse::<u8>() {
        Ok(n) if n <= 100 => Ok(n),
        // All digits, so a parse failure can only be overflow.
        _ => Err(PercentError::OutOfRange),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_works() {
        assert_eq!(add(2, 3), 5);
        assert_eq!(add(-1, 1), 0);
    }

    #[test]
    fn parses_plain_and_percent() {
        assert_eq!(parse_percent("42"), Ok(42));
        assert_eq!(parse_percent("42%"), Ok(42));
        assert_eq!(parse_percent("  42% \n"), Ok(42));
    }

    #[test]
    fn bounds() {
        assert_eq!(parse_percent("0"), Ok(0));
        assert_eq!(parse_percent("100%"), Ok(100));
        assert_eq!(parse_percent("101"), Err(PercentError::OutOfRange));
        assert_eq!(parse_percent("99999999999"), Err(PercentError::OutOfRange));
    }

    #[test]
    fn not_a_number() {
        for s in ["", "%", "abc", "4 2", "-1", "4.5", "42%%"] {
            assert_eq!(parse_percent(s), Err(PercentError::NotANumber), "{s:?}");
        }
    }
}
