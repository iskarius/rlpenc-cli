//! Recursive Length Prefix encoding for byte strings and nested lists.

/// Encode one byte string.
pub fn encode_bytes(payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(payload.len() + 9);
    if payload.len() == 1 && payload[0] < 0x80 {
        out.push(payload[0]);
        return out;
    }
    write_length(payload.len(), 0x80, &mut out);
    out.extend_from_slice(payload);
    out
}

/// Encode a list from items that are already encoded.
pub fn encode_list(items: &[Vec<u8>]) -> Vec<u8> {
    let total: usize = items.iter().map(Vec::len).sum();
    let mut out = Vec::with_capacity(total + 9);
    write_length(total, 0xc0, &mut out);
    for item in items {
        out.extend_from_slice(item);
    }
    out
}

fn write_length(len: usize, offset: u8, out: &mut Vec<u8>) {
    if len <= 55 {
        out.push(offset + len as u8);
        return;
    }
    let wide = big_endian(len);
    out.push(offset + 55 + wide.len() as u8);
    out.extend_from_slice(&wide);
}

fn big_endian(mut value: usize) -> Vec<u8> {
    let mut bytes = Vec::new();
    while value > 0 {
        bytes.push((value & 0xff) as u8);
        value >>= 8;
    }
    bytes.reverse();
    bytes
}

/// A parsed command line item, which may nest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Bytes(Vec<u8>),
    List(Vec<Item>),
}

impl Item {
    /// Encode this item, recursing into lists.
    pub fn encode(&self) -> Vec<u8> {
        match self {
            Item::Bytes(payload) => encode_bytes(payload),
            Item::List(items) => {
                let encoded: Vec<Vec<u8>> = items.iter().map(Item::encode).collect();
                encode_list(&encoded)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hex;

    #[test]
    fn single_bytes_stand_alone_below_offset() {
        assert_eq!(hex::encode(&encode_bytes(&[0x00])), "00");
        assert_eq!(hex::encode(&encode_bytes(&[0x7f])), "7f");
        assert_eq!(hex::encode(&encode_bytes(&[0x80])), "8180");
    }

    #[test]
    fn short_strings_get_a_prefix() {
        assert_eq!(hex::encode(&encode_bytes(b"dog")), "83646f67");
        assert_eq!(hex::encode(&encode_bytes(&[])), "80");
    }

    #[test]
    fn long_payloads_use_length_of_length() {
        let encoded = encode_bytes(&[0x61; 56]);
        assert_eq!(encoded[0], 0xb8);
        assert_eq!(encoded[1], 56);
    }

    #[test]
    fn lists_prefix_their_payload() {
        assert_eq!(hex::encode(&encode_list(&[])), "c0");
        let items = vec![encode_bytes(b"cat"), encode_bytes(b"dog")];
        assert_eq!(hex::encode(&encode_list(&items)), "c88363617483646f67");
    }
}
