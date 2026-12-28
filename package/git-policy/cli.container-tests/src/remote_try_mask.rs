//! Masks of project names,
//! addresses and account numbers in printed lines.

/// Whether one character continues a cloud project identifier.
fn is_project_character(character: char) -> bool {
    return character.is_ascii_alphanumeric() || character == '-';
}

/// Whether one character is part of an address local part or domain.
fn is_address_character(character: char) -> bool {
    return character.is_ascii_alphanumeric()
        || character == '.'
        || character == '-'
        || character == '_'
        || character == '+'
        || character == '@';
}

/// Whether a run of four dot-separated digit groups looks like an IPv4 address.
fn ipv4_length_at(
    text: &str,
    start: usize,
) -> Option<usize> {
    let bytes: &[u8] = text.as_bytes();
    let mut at: usize = start;
    for group in 0..4 {
        let group_start: usize = at;
        while at < bytes.len() && bytes[at].is_ascii_digit() && at - group_start < 3 {
            at += 1;
        }
        if at == group_start {
            return None;
        }
        if group < 3 {
            if at >= bytes.len() || bytes[at] != b'.' {
                return None;
            }
            at += 1;
        }
    }
    if at < bytes.len() && bytes[at].is_ascii_digit() {
        return None;
    }
    return Some(at - start);
}

/// Replace project identifiers,
/// addresses and account numbers in one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const clean = maskLine(raw);
/// ```
pub fn mask_line(line: &str) -> String {
    let mut output: String = String::new();
    let mut at: usize = 0;
    while at < line.len() {
        let rest: &str = &line[at..];
        if rest.starts_with("black-") {
            let end: usize = rest
                .char_indices()
                .skip("black-".len())
                .find(|(_, character)| return !is_project_character(*character))
                .map(|(index, _)| return index)
                .unwrap_or(rest.len());
            output.push_str("(project)");
            at += end;
            continue;
        }
        let character: char = rest.chars().next().unwrap_or('\0');
        if character.is_ascii_digit() {
            let digit_end: usize = rest
                .find(|c: char| return !c.is_ascii_digit())
                .unwrap_or(rest.len());
            if let Some(length) = ipv4_length_at(line, at) {
                output.push_str("(address)");
                at += length;
                continue;
            }
            if digit_end == 12 {
                output.push_str("(number)");
                at += digit_end;
                continue;
            }
            output.push_str(&rest[..digit_end]);
            at += digit_end;
            continue;
        }
        if is_address_character(character) {
            let token_end: usize = rest
                .find(|c: char| return !is_address_character(c))
                .unwrap_or(rest.len());
            let token: &str = &rest[..token_end];
            if token.contains('@') && !token.starts_with('@') && !token.ends_with('@') {
                output.push_str("(address)");
                at += token_end;
                continue;
            }
            output.push_str(token);
            at += token_end;
            continue;
        }
        output.push(character);
        at += character.len_utf8();
    }
    return output;
}
