//! What:
//!     Finds key material,
//!     key fingerprints,
//!     private key headers and ephemeral key names.
//! Why:
//!     A key is alive as long as the machine it reaches,
//!     and the provider holds its name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // branch-scan-keys.ts
//! ```

/// What:
///     Base64 and hex tests,
///     word reading and trailing-period cutting.
/// Why:
///     Key material and ephemeral names are read from words and material runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isBase64, isHexDigit, tokensIn, withoutTrailingDots } from './branch-scan-characters.ts';
/// ```
use crate::characters::{
    is_base64,
    is_hex_digit,
    tokens_in,
    without_trailing_dots,
};

/// What:
///     The names a key's digest is written under.
/// Why:
///     A digest follows its name in base64 characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FINGERPRINT_DIGEST_NAMES = ['SHA256:', 'MD5:'];
/// ```
const FINGERPRINT_DIGEST_NAMES: [&str; 2] = ["SHA256:", "MD5:"];

/// What:
///     The key types whose public material follows the type and one space.
/// Why:
///     Public key material is written after its type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PUBLIC_KEY_TYPE_PREFIXES = ['ssh-ed25519 ', 'ssh-rsa ', ...];
/// ```
const PUBLIC_KEY_TYPE_PREFIXES: [&str; 6] = [
    "ecdsa-sha2-",
    "sk-ecdsa-sha2-",
    "sk-ssh-ed25519@",
    "ssh-dss ",
    "ssh-ed25519 ",
    "ssh-rsa ",
];

/// What:
///     The fewest characters of a digest or key material a line must carry.
/// Why:
///     This separates key material from the word a key is named by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHORTEST_KEY_MATERIAL = 20;
/// ```
const SHORTEST_KEY_MATERIAL: usize = 20;

/// What:
///     The start of a private key header.
/// Why:
///     Only a private key writes this and the end together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRIVATE_KEY_HEADER_START = '-----BEGIN ';
/// ```
const PRIVATE_KEY_HEADER_START: &str = "-----BEGIN ";

/// What:
///     The end of a private key header.
/// Why:
///     Only a private key writes this beside the start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRIVATE_KEY_HEADER_END = 'PRIVATE KEY-----';
/// ```
const PRIVATE_KEY_HEADER_END: &str = "PRIVATE KEY-----";

/// What:
///     The prefix and suffix length of an ephemeral key name.
/// Why:
///     A run gives the key it makes for one machine this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EPHEMERAL_KEY_PREFIX = 'ephemeral-';
/// const EPHEMERAL_SUFFIX_LENGTH = 8;
/// ```
const EPHEMERAL_KEY_PREFIX: &str = "ephemeral-";
/// How many hexadecimal digits follow the ephemeral prefix.
const EPHEMERAL_SUFFIX_LENGTH: usize = 8;

/// What:
///     How many base64 characters start at a position in a line.
/// Why:
///     A fingerprint or public key material begins after its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lengthOfMaterialRunAt({ line: 'SHA256:AbCd', from: 7 }); // 4
/// ```
fn length_of_material_run_at(
    from: usize,
    line: &str,
) -> usize {
    let bytes = line.as_bytes();
    let mut index = from;
    while index < bytes.len() && is_base64(bytes[index]) {
        index += 1;
    }
    return index - from;
}

/// What:
///     Whether a word is the name a run gave the key it made for one machine.
/// Why:
///     The provider holds the name as long as the machine it reaches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// looksLikeAnEphemeralKeyName({ text: name });
/// ```
fn looks_like_an_ephemeral_key_name(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    if !lower.starts_with(EPHEMERAL_KEY_PREFIX) {
        return false;
    }
    let suffix = &lower[EPHEMERAL_KEY_PREFIX.len()..];
    if suffix.len() != EPHEMERAL_SUFFIX_LENGTH {
        return false;
    }
    for byte in suffix.bytes() {
        if !is_hex_digit(byte) {
            return false;
        }
    }
    return true;
}

/// What:
///     Whether a line holds a key,
///     its digest,
///     a private key header or an ephemeral name.
/// Why:
///     Every one of these is a refusing class the scan reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdsKeyMaterial(`the key was ${name}`);
/// ```
pub fn holds_key_material(line: &str) -> bool {
    if line.contains(PRIVATE_KEY_HEADER_START) && line.contains(PRIVATE_KEY_HEADER_END) {
        return true;
    }
    for digest_name in FINGERPRINT_DIGEST_NAMES {
        let at = match line.find(digest_name) {
            Some(found) => found,
            None => continue,
        };
        if length_of_material_run_at(at + digest_name.len(), line) >= SHORTEST_KEY_MATERIAL {
            return true;
        }
    }
    for type_prefix in PUBLIC_KEY_TYPE_PREFIXES {
        let at = match line.find(type_prefix) {
            Some(found) => found,
            None => continue,
        };
        if length_of_material_run_at(at + type_prefix.len(), line) >= SHORTEST_KEY_MATERIAL {
            return true;
        }
    }
    for token in tokens_in(line).iter() {
        let text = without_trailing_dots(token.text);
        if looks_like_an_ephemeral_key_name(text) {
            return true;
        }
    }
    return false;
}
