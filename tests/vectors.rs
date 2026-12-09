//! Integration vectors taken from the RLP specification examples.

use rlpenc::hex::{self, HexError};
use rlpenc::rlp::{encode_bytes, encode_list, Item};

fn show(bytes: &[u8]) -> String {
    hex::encode(bytes)
}

#[test]
fn single_bytes_stand_alone_below_offset() {
    assert_eq!(show(&encode_bytes(&[0x00])), "00");
    assert_eq!(show(&encode_bytes(&[0x7f])), "7f");
    assert_eq!(show(&encode_bytes(&[0x80])), "8180");
}

#[test]
fn empty_values_use_the_short_form() {
    assert_eq!(show(&encode_bytes(&[])), "80");
    assert_eq!(show(&encode_list(&[])), "c0");
}

#[test]
fn short_strings_and_lists() {
    assert_eq!(show(&encode_bytes(b"dog")), "83646f67");
    let pair = vec![encode_bytes(b"cat"), encode_bytes(b"dog")];
    assert_eq!(show(&encode_list(&pair)), "c88363617483646f67");
}

#[test]
fn three_single_bytes() {
    let items: Vec<Vec<u8>> = [0x01u8, 0x02, 0x03]
        .iter()
        .map(|byte| encode_bytes(&[*byte]))
        .collect();
    assert_eq!(show(&encode_list(&items)), "c3010203");
}

#[test]
fn long_payload_switches_to_length_of_length() {
    let encoded = encode_bytes(&[0x61; 56]);
    assert_eq!(encoded.len(), 58);
    assert_eq!(encoded[0], 0xb8);
    assert_eq!(encoded[1], 56);
}

#[test]
fn nested_lists_encode_depth_first() {
    let inner = Item::List(vec![Item::Bytes(vec![0x01]), Item::Bytes(vec![0x02])]);
    let outer = Item::List(vec![inner, Item::Bytes(vec![0x03])]);
    assert_eq!(show(&outer.encode()), "c4c2010203");
}

#[test]
fn odd_hex_length_is_rejected() {
    assert_eq!(hex::decode("0xabc"), Err(HexError::OddLength(3)));
}

#[test]
fn non_hex_digits_are_rejected() {
    assert_eq!(hex::decode("0xzz"), Err(HexError::BadDigit('z')));
}
