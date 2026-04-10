use crate::error::ParseError;

/// Validate the FIX checksum (tag 10).
///
/// Finds the last `\x0110=` sequence, sums all bytes before it (inclusive of
/// that SOH), parses the three-digit decimal value that follows, and compares.
pub fn validate(src: &[u8]) -> Result<(), ParseError> {
    // Find the last occurrence of SOH followed by "10="
    // We search for the byte pattern \x01 1 0 =
    let needle = b"\x0110=";
    let split_pos = find_last(src, needle).ok_or(ParseError::InvalidFieldFormat)?;

    // Bytes to checksum: everything up to and including the SOH at split_pos
    // i.e. src[0..split_pos+1]  (split_pos is the index of \x01)
    let data = &src[..split_pos + 1];
    let computed: u8 = data.iter().fold(0u8, |acc, &b| acc.wrapping_add(b));

    // Parse the 3-digit value that follows "10="
    let value_start = split_pos + needle.len();
    // The checksum field ends at the next SOH (or end of buffer)
    let value_end = src[value_start..]
        .iter()
        .position(|&b| b == b'\x01')
        .map(|p| value_start + p)
        .unwrap_or(src.len());

    let value_bytes = &src[value_start..value_end];
    let expected = parse_checksum_value(value_bytes)?;

    if computed != expected {
        return Err(ParseError::InvalidChecksum {
            expected,
            actual: computed,
        });
    }
    Ok(())
}

/// Parse a 1–3 digit ASCII decimal into a u8.
fn parse_checksum_value(bytes: &[u8]) -> Result<u8, ParseError> {
    if bytes.is_empty() || bytes.len() > 3 {
        return Err(ParseError::InvalidFieldFormat);
    }
    let mut n: u32 = 0;
    for &b in bytes {
        if !b.is_ascii_digit() {
            return Err(ParseError::InvalidFieldFormat);
        }
        n = n * 10 + (b - b'0') as u32;
    }
    if n > 255 {
        return Err(ParseError::InvalidFieldFormat);
    }
    Ok(n as u8)
}

/// Find the last occurrence of `needle` in `haystack`.
/// Returns the byte index of the start of the last match, or `None`.
fn find_last(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return None;
    }
    let limit = haystack.len() - needle.len();
    // Walk backwards
    for i in (0..=limit).rev() {
        if haystack[i..i + needle.len()] == *needle {
            return Some(i);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_last() {
        let data = b"abc\x0110=123\x01";
        assert_eq!(find_last(data, b"\x0110="), Some(3));
    }

    #[test]
    fn test_parse_checksum_value() {
        assert_eq!(parse_checksum_value(b"003"), Ok(3));
        assert_eq!(parse_checksum_value(b"255"), Ok(255));
        assert_eq!(parse_checksum_value(b"0"), Ok(0));
    }
}
