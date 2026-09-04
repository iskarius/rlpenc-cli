//! Hex decoding and encoding helpers with no external crates.

use std::fmt;

/// Errors returned while decoding a hex string.
#[derive(Debug, PartialEq, Eq)]
pub enum HexError {
    /// The digit count is odd, so the input cannot map to whole bytes.
    OddLength(usize),
    /// A character outside `[0-9a-fA-F]` appeared in the payload.
    BadDigit(char),
}

impl fmt::Display for HexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HexError::OddLength(len) => write!(f, "hex string has odd length {}", len),
            HexError::BadDigit(ch) => write!(f, "invalid hex digit {:?}", ch),
        }
    }
}

impl std::error::Error for HexError {}

/// Strip an optional `0x` or `0X` prefix.
pub fn strip_prefix(input: &str) -> &str {
    input
        .strip_prefix("0x")
        .or_else(|| input.strip_prefix("0X"))
        .unwrap_or(input)
}

/// Decode hex text into raw bytes.
pub fn decode(input: &str) -> Result<Vec<u8>, HexError> {
    let digits = strip_prefix(input);
    if digits.len() % 2 != 0 {
        return Err(HexError::OddLength(digits.len()));
    }
    let raw = digits.as_bytes();
    let mut out = Vec::with_capacity(raw.len() / 2);
    for pair in raw.chunks(2) {
        let hi = nibble(pair[0])?;
        let lo = nibble(pair[1])?;
        out.push((hi << 4) | lo);
    }
    Ok(out)
}

/// Render bytes as lowercase hex without a prefix.
pub fn encode(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(DIGITS[(byte >> 4) as usize] as char);
        out.push(DIGITS[(byte & 0x0f) as usize] as char);
    }
    out
}

fn nibble(byte: u8) -> Result<u8, HexError> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        other => Err(HexError::BadDigit(other as char)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_with_and_without_prefix() {
        assert_eq!(decode("0xdead").unwrap(), vec![0xde, 0xad]);
        assert_eq!(decode("DEAD").unwrap(), vec![0xde, 0xad]);
    }

    #[test]
    fn rejects_odd_length() {
        assert_eq!(decode("0xabc"), Err(HexError::OddLength(3)));
    }

    #[test]
    fn round_trips_bytes() {
        let bytes = [0x00, 0x7f, 0x80, 0xff];
        assert_eq!(encode(&bytes), "007f80ff");
        assert_eq!(decode(&encode(&bytes)).unwrap(), bytes.to_vec());
    }
}
