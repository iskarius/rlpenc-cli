# rlpenc-cli

Encoder for Ethereum's Recursive Length Prefix format. I got tired of pasting
payloads into a web tool every time I needed to check a nested list, so this is
a small std-only CLI that takes bytes in and prints hex out.

## Behavior

- Byte strings and nested lists both follow the RLP length prefixes.
- A single byte below `0x80` is emitted as itself, with no prefix.
- Payloads of 56 bytes or more use the long form: `0xb7 + len_of_len` for
  strings, `0xf7 + len_of_len` for lists.
- Arguments starting with `0x` are decoded as hex, everything else is taken as
  UTF-8 text.
- Brackets nest: `[0x01,[0x02,0x03]]`.
- `--flat` drops the outer list and prints one hex line per argument.

## Usage

    $ rlpenc 0x01,0x02,0x03
    c3010203

    $ rlpenc --flat dog
    83646f67

    $ rlpenc 0x68656c6c6f,[0x01,0x02]
    c98568656c6c6fc20102

    $ rlpenc --flat ""
    80

## Edge cases

- A bare argument is never quoted for you; `dog` encodes the three bytes of the
  word.
- An empty argument inside a list is the empty string, `0x80`.
- Odd-length hex, stray digits, and unclosed brackets stop the run with status 2.
- This is an encoder only. There is no decoder and no streaming mode.

## Tests

    cargo test

Vectors come from the spec examples plus the nesting cases above.

Source: https://github.com/iskarius/rlpenc-cli
