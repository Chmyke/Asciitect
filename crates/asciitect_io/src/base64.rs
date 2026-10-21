//! ROLE: Standard base64 (RFC 4648, with `=` padding), by hand: the one dependency it would
//! take is not worth a line of `Cargo.lock`.

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// `bytes` as base64 text: four characters for each three bytes, the last group padded.
pub fn encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for group in bytes.chunks(3) {
        let n = group
            .iter()
            .enumerate()
            .fold(0u32, |n, (at, &byte)| n | u32::from(byte) << (16 - 8 * at));
        // A group of one byte has two characters of data, one of two bytes has three.
        for at in 0..4 {
            if at <= group.len() {
                out.push(char::from(ALPHABET[(n >> (18 - 6 * at)) as usize & 63]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// The bytes `text` spells, or `None` when it is not canonical base64: a length that is not a
/// multiple of four, a character outside the standard alphabet, `=` anywhere but the end,
/// or bits left over in the last group (two texts never spell the same bytes).
pub fn decode(text: &str) -> Option<Vec<u8>> {
    let text = text.as_bytes();
    if !text.len().is_multiple_of(4) {
        return None;
    }
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    let (groups, _) = text.as_chunks::<4>();
    for (at, group) in groups.iter().enumerate() {
        // Only the last group is padded, with one or two `=` at its end.
        let padding = if at + 1 == groups.len() {
            group.iter().rev().take_while(|&&c| c == b'=').count()
        } else {
            0
        };
        if padding > 2 {
            return None;
        }
        let mut n = 0u32;
        for &c in &group[..4 - padding] {
            n = n << 6 | u32::from(sextet(c)?);
        }
        n <<= 6 * padding;
        // The bits after the last whole byte must be zero.
        if n & ((1 << (8 * padding)) - 1) != 0 {
            return None;
        }
        let bytes = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
        out.extend_from_slice(&bytes[..3 - padding]);
    }
    Some(out)
}

/// The six bits a character of the alphabet stands for.
fn sextet(c: u8) -> Option<u8> {
    match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_the_rfc_4648_examples() {
        let examples = [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ];
        for (plain, coded) in examples {
            assert_eq!(encode(plain.as_bytes()), coded, "{plain:?}");
            assert_eq!(decode(coded), Some(plain.as_bytes().to_vec()), "{coded:?}");
        }
    }

    #[test]
    fn encodes_every_byte_value_with_the_standard_alphabet() {
        // 0xfb 0xff 0xbf is the group that spells `+/+/`: the two characters a URL-safe
        // alphabet would write differently.
        assert_eq!(encode(&[0xfb, 0xff, 0xbf]), "+/+/");
        let all: Vec<u8> = (0..=255).collect();
        let coded = encode(&all);
        assert_eq!(coded.len(), 344);
        // 256 = 85 * 3 + 1: the last group holds the byte 255 alone.
        assert!(coded.ends_with("/w=="), "{coded}");
        assert_eq!(decode(&coded), Some(all));
    }

    #[test]
    fn decodes_what_it_encodes() {
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 24) as u8
        };
        for len in 0..=300usize {
            let bytes: Vec<u8> = (0..len).map(|_| next()).collect();
            let coded = encode(&bytes);
            assert_eq!(coded.len(), len.div_ceil(3) * 4, "{len} bytes");
            assert_eq!(decode(&coded), Some(bytes), "{len} bytes");
        }
    }

    #[test]
    fn refuses_a_bad_character_or_length() {
        let refused = [
            "Zm9",      // a length that is not a multiple of four
            "Zm9v!",    // a character outside the alphabet, and the length again
            "Zm9v\n",   // a line ending is the caller's to remove
            "Zm 9",     // a space inside
            "Zm9-",     // the URL-safe alphabet is not this one
            "Z===",     // three paddings
            "=Zm9",     // padding first
            "Zg=a",     // padding, then a character
            "Zg==Zg==", // padding before the end
            "Zh==",     // bits left over after the byte
            "Zm9=",     // bits left over after the two bytes
        ];
        for text in refused {
            assert_eq!(decode(text), None, "{text:?}");
        }
        assert_eq!(decode("é"), None, "a multi-byte character");
    }
}
