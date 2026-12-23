//! The same exported function without the candidate:
//! an ASCII-lowercasing key.

/// Writes the ASCII-lowercased bytes of `input` into `out`;
/// returns its length
/// or `usize::MAX` when `out` is too small.
#[unsafe(no_mangle)]
pub extern "Rust" fn search_tie_order_key(input: &str, out: &mut [u8]) -> usize {
    let bytes = input.as_bytes();
    if bytes.len() > out.len() {
        return usize::MAX;
    }
    for (index, byte) in bytes.iter().enumerate() {
        out[index] = byte.to_ascii_lowercase();
    }
    bytes.len()
}
