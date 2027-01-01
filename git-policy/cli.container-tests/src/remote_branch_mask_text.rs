//! What:
//!  Machine-name,
//!  address and provider-identifier masking for one branch step output.
//! Why:
//!  Kept logs must not carry terminal colours,
//!  rented machine names,
//!  addresses or provider identifiers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! maskMachineText({ text, letters, testLetters });
//! ```

/// Remove terminal colour escapes from text.
fn strip_ansi_escapes(text: &str) -> String {
    // What: `output` collects the text with colour escape sequences removed.
    // Why:  kept logs never keep terminal colour control bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // text.replaceAll(/\x1b\[[0-9;]*m/gu, '');
    // ```
    let mut output: String = String::new();
    // What: `characters` are the text's chars with byte offsets.
    // Why:  scanning by char keeps UTF-8 boundaries while detecting ESC.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const character of text) { ... }
    // ```
    let mut characters = text.char_indices().peekable();
    while let Some((_, character)) = characters.next() {
        if character != '\u{1b}' {
            output.push(character);
            continue;
        }
        // What: `matched` records whether a complete colour escape ended at `m`.
        // Why:  only ESC [ digits/semicolons m is a colour escape.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let matched = false;
        // ```
        let mut matched: bool = false;
        // What: `peekable` looks ahead without consuming the next ordinary character.
        // Why:  a non-escape ESC stays in the kept text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (next is digit or ; or m) ...
        // ```
        let mut lookahead = characters.clone();
        let mut after_escape = lookahead.next();
        if let Some((_, '[')) = after_escape {
            loop {
                after_escape = lookahead.next();
                match after_escape {
                    Some((_, next_char)) if next_char.is_ascii_digit() || next_char == ';' => {}
                    Some((_, 'm')) => {
                        matched = true;
                        characters = lookahead;
                        break;
                    }
                    _ => break,
                }
            }
        }
        if !matched {
            output.push(character);
        }
    }
    return output;
}

/// Whether one character is an ASCII regex word character.
pub(crate) fn is_word_character(character: char) -> bool {
    // What: `is_ascii_alphanumeric` or underscore matches JS `\w`.
    // Why:  regex word boundaries use this set.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // /[A-Za-z0-9_]/.test(character)
    // ```
    return character.is_ascii_alphanumeric() || character == '_';
}

/// Whether the position before a byte offset is a word boundary.
fn boundary_before(
    text: &str,
    offset: usize,
) -> bool {
    // What: `previous` is the char immediately before the offset, if any.
    // Why:  `\b` holds when one side is a word char and the other is not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const previous = text[offset - 1];
    // ```
    let previous: Option<char> = text[..offset].chars().next_back();
    // What: `next` is the char at the offset.
    // Why:  the boundary compares the two sides.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const next = text[offset];
    // ```
    let next: Option<char> = text[offset..].chars().next();
    // What: `left_word` and `right_word` are the two word-character flags.
    // Why:  a boundary exists exactly when they differ.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return isWord(previous) !== isWord(next);
    // ```
    let left_word: bool = previous.is_some_and(is_word_character);
    let right_word: bool = next.is_some_and(is_word_character);
    return left_word != right_word;
}

/// Replace machine names of both configured two-letter prefixes.
fn mask_machine_names(
    text: &str,
    letters: &str,
    test_letters: &str,
) -> String {
    // What: `output` collects text with each machine name replaced by `<machine>`.
    // Why:  kept logs must not name a rented machine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // text.replaceAll(namePattern, '<machine>');
    // ```
    let mut output: String = String::new();
    // What: `offset` is the current byte position in the input.
    // Why:  replacements advance one match at a time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let offset = 0;
    // ```
    let mut offset: usize = 0;
    while offset < text.len() {
        // What: `rest` borrows the text from the current position.
        // Why:  matching prefixes and names works on the remaining slice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rest = text.slice(offset);
        // ```
        let rest: &str = &text[offset..];
        // What: `matched` is the length of one matched machine-name token.
        // Why:  zero means no match at this position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let matched = 0;
        // ```
        let mut matched: usize = 0;
        if boundary_before(text, offset) {
            // What: `start` skips an optional `mvm-` prefix.
            // Why:  the mask covers both plain and provider-prefixed machine names.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const start = rest.startsWith('mvm-') ? 4 : 0;
            // ```
            let start: usize = if rest.starts_with("mvm-") { 4 } else { 0 };
            // What: `after_prefix` is the text after optional mvm-.
            // Why:  the two-letter prefix follows it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const after = rest.slice(start);
            // ```
            let after_prefix: &str = &rest[start..];
            // What: `chosen` is the matching two-letter prefix, if either matches.
            // Why:  the two configured prefixes may differ.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const chosen = after.startsWith(letters) ? letters : after.startsWith(testLetters) ? testLetters : '';
            // ```
            let chosen: &str = if after_prefix.starts_with(letters) {
                letters
            } else if after_prefix.starts_with(test_letters) {
                test_letters
            } else {
                ""
            };
            if !chosen.is_empty() && after_prefix[chosen.len()..].starts_with('-') {
                // What: `name_start` is where the machine name characters begin.
                // Why:  the hyphen after the two-letter prefix is part of the token.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const nameStart = start + chosen.length;
                // ```
                let name_start: usize = start + chosen.len();
                // What: `name_length` consumes [A-Za-z0-9-]+ after the prefix.
                // Why:  machine names continue through hyphens and digits.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // let nameLength = 1; while (/[A-Za-z0-9-]/.test(...)) nameLength++;
                // ```
                let mut name_length: usize = 1;
                for character in rest[name_start + 1..].chars() {
                    let allowed: bool = character.is_ascii_alphanumeric() || character == '-';
                    if !allowed {
                        break;
                    }
                    name_length += character.len_utf8();
                }
                matched = name_start + name_length;
            }
        }
        if matched > 0 {
            output.push_str("<machine>");
            offset += matched;
            continue;
        }
        // What: `next` is the next whole char to copy unchanged.
        // Why:  text without a match keeps its original bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // output += text[offset]; offset += 1;
        // ```
        let next: Option<char> = rest.chars().next();
        match next {
            Some(character) => {
                output.push(character);
                offset += character.len_utf8();
            }
            None => break,
        }
    }
    return output;
}

/// The byte length of one IPv4 address starting at an offset,
/// zero when none does.
fn ipv4_length(
    text: &str,
    offset: usize,
) -> usize {
    // What: `position` walks the four dot-separated digit groups.
    // Why:  the address pattern is four groups of one to three digits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let position = offset;
    // ```
    let mut position: usize = offset;
    if !boundary_before(text, offset) {
        return 0;
    }
    for group in 0..4 {
        // What: `digits` counts digits in this group.
        // Why:  each group holds one to three digits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let digits = 0;
        // ```
        let mut digits: usize = 0;
        while digits < 3 {
            match text[position..].chars().next() {
                Some(character) if character.is_ascii_digit() => {
                    position += 1;
                    digits += 1;
                }
                _ => break,
            }
        }
        if digits == 0 {
            return 0;
        }
        // What: `next_is_digit` rejects a fourth digit in this group.
        // Why:  regex backtracking cannot accept four digits before a dot or end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (/\d/.test(text[position] ?? '')) return 0;
        // ```
        let next_is_digit: bool = text[position..]
            .chars()
            .next()
            .is_some_and(|character| return character.is_ascii_digit());
        if next_is_digit {
            return 0;
        }
        if group < 3 {
            if !text[position..].starts_with('.') {
                return 0;
            }
            position += 1;
        }
    }
    // What: `end_boundary` requires a word boundary after the final group.
    // Why:  the pattern ends with `\b`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!boundaryAfter(text, position)) return 0;
    // ```
    let next: Option<char> = text[position..].chars().next();
    let next_word: bool = next.is_some_and(is_word_character);
    if next_word {
        return 0;
    }
    return position - offset;
}

/// Replace IPv4 addresses with `<address>`.
fn mask_addresses(text: &str) -> String {
    // What: `output` collects text with each address replaced.
    // Why:  logs must not carry machine addresses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // text.replaceAll(/\b\d{1,3}(?:\.\d{1,3}){3}\b/gu, '<address>');
    // ```
    let mut output: String = String::new();
    // What: `offset` walks the input one character or match at a time.
    // Why:  replacements must preserve non-matching bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let offset = 0;
    // ```
    let mut offset: usize = 0;
    while offset < text.len() {
        // What: `length` is the address match length at this offset.
        // Why:  zero means copy one character unchanged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const length = matchAddress(text, offset);
        // ```
        let length: usize = ipv4_length(text, offset);
        if length > 0 {
            output.push_str("<address>");
            offset += length;
            continue;
        }
        // What: `character` is the next whole UTF-8 character.
        // Why:  copying whole characters keeps valid text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // output += text[offset]; offset += 1;
        // ```
        match text[offset..].chars().next() {
            Some(character) => {
                output.push(character);
                offset += character.len_utf8();
            }
            None => break,
        }
    }
    return output;
}

/// Whether one byte is a lowercase hexadecimal digit.
fn is_hex(byte: u8) -> bool {
    // What: `is_ascii_hexdigit` accepts upper too, so the range checks lowercase letters.
    // Why:  the identifier pattern lists [0-9a-f] only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // /[0-9a-f]/.test(character)
    // ```
    return byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte);
}

/// The byte length of one provider identifier at an offset.
fn identifier_length(
    text: &str,
    offset: usize,
) -> usize {
    // What: `bytes` is the input byte slice for ASCII pattern checks.
    // Why:  identifiers are ASCII hex and hyphens.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = new TextEncoder().encode(text);
    // ```
    let bytes: &[u8] = text.as_bytes();
    if offset >= bytes.len() || !boundary_before(text, offset) {
        return 0;
    }
    // What: `uuid_length` tries the hyphenated eight-hex-plus-run alternative.
    // Why:  a provider UUID has an eight-character prefix and a long tail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // /^[0-9a-f]{8}-[0-9a-f-]{20,}\b/.test(rest)
    // ```
    let mut uuid_length: usize = 0;
    if offset + 9 <= bytes.len()
        && bytes[offset..offset + 8]
            .iter()
            .all(|byte| return is_hex(*byte))
        && bytes[offset + 8] == b'-'
    {
        // What: `end` extends through hex digits and hyphens.
        // Why:  the second alternative uses [0-9a-f-].
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let end = offset + 9;
        // ```
        let mut end: usize = offset + 9;
        while end < bytes.len() && (is_hex(bytes[end]) || bytes[end] == b'-') {
            end += 1;
        }
        // What: `tail_length` must reach twenty characters after the prefix.
        // Why:  the identifier shape requires that minimum length.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (end - (offset + 9) >= 20) ...
        // ```
        let mut tail_end: usize = end;
        while tail_end >= offset + 9 + 20 {
            let next_is_word: bool = bytes
                .get(tail_end)
                .is_some_and(|byte| return byte.is_ascii_alphanumeric() || *byte == b'_');
            let last_is_word: bool = is_hex(bytes[tail_end - 1]);
            if last_is_word != next_is_word {
                uuid_length = tail_end - offset;
                break;
            }
            tail_end -= 1;
        }
    }
    // What: `long_length` tries the bare run of thirty-two or more hex digits.
    // Why:  provider identifiers also appear without hyphens.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // /^[0-9a-f]{32,}\b/.test(rest)
    // ```
    let mut long_length: usize = 0;
    let mut end: usize = offset;
    while end < bytes.len() && is_hex(bytes[end]) {
        end += 1;
    }
    if end - offset >= 32 {
        // What: `next_is_word` checks the word boundary after the run.
        // Why:  a longer adjacent word character prevents a boundary.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const next = text[end];
        // ```
        let next_is_word: bool = bytes
            .get(end)
            .is_some_and(|byte| return byte.is_ascii_alphanumeric() || *byte == b'_');
        if !next_is_word {
            long_length = end - offset;
        }
    }
    return std::cmp::max(uuid_length, long_length);
}

/// Replace provider identifiers with `<id>`.
fn mask_identifiers(text: &str) -> String {
    // What: `output` collects text with each provider identifier replaced.
    // Why:  logs must not carry provider resource identifiers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // text.replaceAll(identifierPattern, '<id>');
    // ```
    let mut output: String = String::new();
    // What: `offset` walks the input one character or match at a time.
    // Why:  unmatched text stays byte-identical.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let offset = 0;
    // ```
    let mut offset: usize = 0;
    while offset < text.len() {
        // What: `length` is the identifier match length at this offset.
        // Why:  zero copies one character.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const length = matchIdentifier(text, offset);
        // ```
        let length: usize = identifier_length(text, offset);
        if length > 0 {
            output.push_str("<id>");
            offset += length;
            continue;
        }
        match text[offset..].chars().next() {
            Some(character) => {
                output.push(character);
                offset += character.len_utf8();
            }
            None => break,
        }
    }
    return output;
}

/// Mask machine names,
/// IPv4 addresses and provider identifiers in one output.
pub fn mask_machine_text(
    text: &str,
    letters: &str,
    test_letters: &str,
) -> String {
    // What: `plain` strips terminal colours first.
    // Why:  later matches must not see escape digits inside machine tokens.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plain = text.replaceAll(ANSI_ESCAPE, '');
    // ```
    let plain: String = strip_ansi_escapes(text);
    // What: `without_machines` replaces the two machine-name prefixes.
    // Why:  the mask order follows the TypeScript replacements.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const withoutMachines = plain.replaceAll(namePattern, '<machine>');
    // ```
    let without_machines: String = mask_machine_names(plain.as_str(), letters, test_letters);
    // What: `without_addresses` replaces IPv4 addresses.
    // Why:  address replacement runs after machine masking.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const withoutAddresses = withoutMachines.replaceAll(addressPattern, '<address>');
    // ```
    let without_addresses: String = mask_addresses(without_machines.as_str());
    // What: `mask_identifiers` returns the final masked text.
    // Why:  provider identifiers are replaced last.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return withoutAddresses.replaceAll(identifierPattern, '<id>');
    // ```
    return mask_identifiers(without_addresses.as_str());
}
