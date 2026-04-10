use memchr::memchr;

use crate::checksum;
use crate::error::ParseError;
use crate::fields::{TAG_BEGIN_STRING, TAG_CHECKSUM, TAG_MSG_TYPE};

// -----------------------------------------------------------------------
// RawMessage
// -----------------------------------------------------------------------

/// A parsed-but-not-decoded FIX message.  Holds a reference to the original
/// byte buffer — zero allocation.
#[derive(Debug)]
pub struct RawMessage<'a> {
    src: &'a [u8],
}

impl<'a> RawMessage<'a> {
    /// Validate that the buffer looks like a FIX message (starts with tag 8)
    /// and return a `RawMessage` wrapping it.
    pub fn parse(src: &'a [u8]) -> Result<Self, ParseError> {
        if src.is_empty() {
            return Err(ParseError::MissingBeginString);
        }
        // Quick check: first field must be 8=FIX...
        let mut pos = 0usize;
        match next_field(src, &mut pos) {
            Some((TAG_BEGIN_STRING, _)) => {}
            _ => return Err(ParseError::MissingBeginString),
        }
        Ok(RawMessage { src })
    }

    /// Return an iterator over all `(tag, value)` pairs.
    /// Tag 10 (checksum) is skipped — use `validate_checksum` instead.
    pub fn fields(&self) -> FieldIter<'a> {
        FieldIter {
            src: self.src,
            pos: 0,
        }
    }

    /// Find tag 35 (MsgType) and return its raw value slice.
    pub fn msg_type(&self) -> Result<&'a [u8], ParseError> {
        for (tag, val) in self.fields() {
            if tag == TAG_MSG_TYPE {
                return Ok(val);
            }
        }
        Err(ParseError::MissingRequiredField(TAG_MSG_TYPE))
    }

    /// Validate the checksum field (tag 10).
    pub fn validate_checksum(&self) -> Result<(), ParseError> {
        checksum::validate(self.src)
    }
}

// -----------------------------------------------------------------------
// FieldIter
// -----------------------------------------------------------------------

pub struct FieldIter<'a> {
    pub(crate) src: &'a [u8],
    pub(crate) pos: usize,
}

impl<'a> Iterator for FieldIter<'a> {
    type Item = (u32, &'a [u8]);

    fn next(&mut self) -> Option<Self::Item> {
        let (tag, val) = next_field(self.src, &mut self.pos)?;
        // Checksum is always the last field — stop iteration here rather than
        // scanning past it, and skip emitting it (validated separately).
        if tag == TAG_CHECKSUM {
            return None;
        }
        Some((tag, val))
    }
}

// -----------------------------------------------------------------------
// Hot-path field scanner
// -----------------------------------------------------------------------

/// Extract the next `tag=value` field from `src` starting at `*pos`.
/// Advances `*pos` past the trailing SOH.
/// Returns `None` when there are no more fields.
pub(crate) fn next_field<'a>(src: &'a [u8], pos: &mut usize) -> Option<(u32, &'a [u8])> {
    let slice = &src[*pos..];
    let soh = memchr(b'\x01', slice)?;
    let field = &slice[..soh];
    *pos += soh + 1;

    // Find the '=' separator (fields are short — scalar scan is fine).
    let eq = field.iter().position(|&b| b == b'=')?;
    let tag = parse_tag(&field[..eq])?;
    let val = &field[eq + 1..];
    Some((tag, val))
}

/// Parse an ASCII decimal tag number into a `u32`.  Returns `None` on any
/// non-digit byte.  FIX tags are at most 5 digits so no overflow is possible.
pub(crate) fn parse_tag(bytes: &[u8]) -> Option<u32> {
    if bytes.is_empty() || bytes.len() > 5 {
        return None;
    }
    let mut n: u32 = 0;
    for &b in bytes {
        let d = b.wrapping_sub(b'0');
        if d > 9 {
            return None;
        }
        n = n * 10 + d as u32;
    }
    Some(n)
}

// -----------------------------------------------------------------------
// f64 parsing helper (used by message modules)
// -----------------------------------------------------------------------

/// Parse an ASCII decimal float from a byte slice.
///
/// Hand-rolled to avoid the stdlib Grisu/Dragon4 path, which handles NaN, Inf,
/// scientific notation, and other cases that never appear in FIX numeric fields.
/// Handles optional leading '-' and an optional decimal point; no scientific
/// notation, no whitespace.
pub(crate) fn parse_f64(bytes: &[u8]) -> Result<f64, ParseError> {
    if bytes.is_empty() {
        return Err(ParseError::InvalidFieldFormat);
    }

    let (bytes, neg) = if bytes[0] == b'-' {
        (&bytes[1..], true)
    } else {
        (bytes, false)
    };

    if bytes.is_empty() {
        return Err(ParseError::InvalidFieldFormat);
    }

    let mut int_part: u64 = 0;
    let mut i = 0;

    while i < bytes.len() && bytes[i] != b'.' {
        let d = bytes[i].wrapping_sub(b'0');
        if d > 9 {
            return Err(ParseError::InvalidFieldFormat);
        }
        int_part = int_part * 10 + d as u64;
        i += 1;
    }

    let mut result = int_part as f64;

    if i < bytes.len() {
        // skip the '.'
        i += 1;
        let mut frac: u64 = 0;
        let mut scale: u64 = 1;
        while i < bytes.len() {
            let d = bytes[i].wrapping_sub(b'0');
            if d > 9 {
                return Err(ParseError::InvalidFieldFormat);
            }
            frac = frac * 10 + d as u64;
            scale *= 10;
            i += 1;
        }
        result += frac as f64 / scale as f64;
    }

    Ok(if neg { -result } else { result })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_tag() {
        assert_eq!(parse_tag(b"35"), Some(35));
        assert_eq!(parse_tag(b"151"), Some(151));
        assert_eq!(parse_tag(b""), None);
        assert_eq!(parse_tag(b"abc"), None);
    }

    #[test]
    fn test_next_field_basic() {
        let src = b"35=D\x0149=CLIENT\x01";
        let mut pos = 0;
        assert_eq!(next_field(src, &mut pos), Some((35, b"D".as_ref())));
        assert_eq!(next_field(src, &mut pos), Some((49, b"CLIENT".as_ref())));
        assert_eq!(next_field(src, &mut pos), None);
    }
}
