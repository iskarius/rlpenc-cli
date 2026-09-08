//! Command line front end: parse arguments, encode items, print hex.

use std::env;
use std::process::ExitCode;

use rlpenc::hex;
use rlpenc::rlp::Item;

const USAGE: &str = "\
rlpenc - encode byte strings into RLP and print hex

usage:
  rlpenc [options] <item>[,<item>...]

items:
  0xdeadbeef    hex payload
  hello         literal UTF-8 bytes
  [a,[b,c]]     nested list

options:
  -f, --flat     encode each argument on its own, one line each
  -h, --help     print this text
  -V, --version  print the crate version

exit codes:
  0  success
  2  bad flag, bad hex, or unclosed list";

fn main() -> ExitCode {
    match run(env::args().skip(1).collect()) {
        Ok(lines) => {
            for line in lines {
                println!("{}", line);
            }
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("rlpenc: {}", message);
            ExitCode::from(2)
        }
    }
}

fn run(args: Vec<String>) -> Result<Vec<String>, String> {
    let mut flat = false;
    let mut positional: Vec<String> = Vec::new();
    for arg in args {
        match arg.as_str() {
            "-h" | "--help" => return Ok(vec![USAGE.to_string()]),
            "-V" | "--version" => return Ok(vec![env!("CARGO_PKG_VERSION").to_string()]),
            "-f" | "--flat" => flat = true,
            other if other.starts_with('-') && other.len() > 1 => {
                return Err(format!("unknown flag {}", other));
            }
            other => positional.push(other.to_string()),
        }
    }
    if positional.is_empty() {
        return Err("no items given, try --help".to_string());
    }
    let mut lines = Vec::new();
    if flat {
        for arg in &positional {
            for part in split_top_level(arg) {
                lines.push(hex::encode(&parse_group(&part)?.encode()));
            }
        }
    } else {
        let joined = positional.join(",");
        let root = parse_group(&format!("[{}]", joined))?;
        lines.push(hex::encode(&root.encode()));
    }
    Ok(lines)
}

fn parse_group(input: &str) -> Result<Item, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Ok(Item::Bytes(Vec::new()));
    }
    if let Some(rest) = trimmed.strip_prefix('[') {
        let inner = rest
            .strip_suffix(']')
            .ok_or_else(|| format!("unclosed list in {:?}", trimmed))?;
        if inner.trim().is_empty() {
            return Ok(Item::List(Vec::new()));
        }
        let mut items = Vec::new();
        for part in split_top_level(inner) {
            items.push(parse_group(&part)?);
        }
        return Ok(Item::List(items));
    }
    if trimmed.starts_with("0x") || trimmed.starts_with("0X") {
        let bytes = hex::decode(trimmed).map_err(|err| err.to_string())?;
        return Ok(Item::Bytes(bytes));
    }
    Ok(Item::Bytes(trimmed.as_bytes().to_vec()))
}

fn split_top_level(input: &str) -> Vec<String> {
    if input.is_empty() {
        return vec![String::new()];
    }
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut depth = 0usize;
    for ch in input.chars() {
        match ch {
            '[' => {
                depth += 1;
                current.push(ch);
            }
            ']' => {
                depth = depth.saturating_sub(1);
                current.push(ch);
            }
            ',' if depth == 0 => {
                parts.push(std::mem::take(&mut current));
            }
            _ => current.push(ch),
        }
    }
    parts.push(current);
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_only_at_the_top_level() {
        assert_eq!(
            split_top_level("0x01,[0x02,0x03],hi"),
            vec!["0x01", "[0x02,0x03]", "hi"]
        );
    }

    #[test]
    fn empty_text_is_empty_bytes() {
        assert_eq!(hex::encode(&parse_group("").unwrap().encode()), "80");
    }

    #[test]
    fn brackets_build_nested_lists() {
        let item = parse_group("[0x01,[0x02,0x03]]").unwrap();
        assert_eq!(hex::encode(&item.encode()), "c401c20203");
    }
}
