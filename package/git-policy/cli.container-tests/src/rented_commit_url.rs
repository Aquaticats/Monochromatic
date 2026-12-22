//! What:
//!  A small URL reader matching the parts Node's URL parser gives the rented commit address code.
//! Why:
//!  The anonymous remote URL strips userinfo,
//!  query and fragment after HTTP,
//!  HTTPS,
//!  SSH or Git URL parsing,
//!  and rejects text that is no URL.
//!  The crate has no URL library dependency,
//!  so the supported parsing subset lives here.
//!  Its limits are stated in the fixture README:
//!  ASCII hosts and the captured URL shapes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const parsed = URL.canParse(text) ? new URL(text) : undefined;
//! ```

/// What:
///     `ParsedWebUrl` holds the parts the anonymous-address decision reads.
///     Its sibling a whole WHATWG URL object would hold origin,
///     credentials and setters this crate does not use.
/// Why:
///     the caller needs protocol,
///     host,
///     hostname and pathname only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ParsedWebUrl = { protocol: string; hostname: string; host: string; pathname: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedWebUrl {
    /// What:
    ///     `protocol` is the lowercase scheme with its colon,
    ///     such as `https:`.
    ///     Its sibling without the colon would need every comparison to add one.
    /// Why:
    ///     the TypeScript compares `parsed.protocol` with `http:` and similar.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// protocol: string;
    /// ```
    pub protocol: String,
    /// What:
    ///     `hostname` is the host without its port;
    ///     IPv6 keeps its brackets.
    ///     Its sibling `host` includes a port when one is written.
    /// Why:
    ///     SSH and Git URLs drop their port when rewritten to HTTPS.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hostname: string;
    /// ```
    pub hostname: String,
    /// What:
    ///     `host` is the hostname and any non-default port.
    ///     Its sibling `hostname` omits the port.
    /// Why:
    ///     HTTP and HTTPS URLs keep a non-default port in the anonymous URL.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// host: string;
    /// ```
    pub host: String,
    /// What:
    ///     `pathname` is the percent-encoded path,
    ///     `/` for an empty HTTP or HTTPS path and empty for an empty SSH or Git path.
    ///     Its sibling the raw input path would keep spaces unescaped.
    /// Why:
    ///     the anonymous URL is built from these exact parsed parts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pathname: string;
    /// ```
    pub pathname: String,
}

/// Whether one character must be percent-encoded in a path.
fn path_needs_encoding(character: char) -> bool {
    return character <= ' '
        || matches!(
            character,
            '"' | '#' | '<' | '>' | '?' | '`' | '{' | '}' | '\u{7f}'
        )
        || !character.is_ascii();
}

/// Percent-encode one path text,
/// replacing special-scheme backslashes when asked.
fn encode_path(
    raw_path: &str,
    backslash_is_separator: bool,
) -> String {
    // What: `String::new` makes an empty owned output buffer.
    // Why:  encoded bytes and copied ASCII characters accumulate in order.
    let mut encoded: String = String::new();
    for character in raw_path.chars() {
        if backslash_is_separator && character == '\\' {
            encoded.push('/');
            continue;
        }
        if !path_needs_encoding(character) {
            encoded.push(character);
            continue;
        }
        // What: `encode_utf8` writes the character into a stack buffer and borrows its UTF-8 bytes.
        // Why:  URL paths encode non-ASCII characters as their UTF-8 byte escapes.
        let mut byte_buffer: [u8; 4] = [0; 4];
        for byte in character.encode_utf8(&mut byte_buffer).as_bytes() {
            // What: `format!` formats one byte as two uppercase hexadecimal digits prefixed by `%`.
            // Why:  Node's URL path encoder writes `%20` for a space.
            encoded.push_str(format!("%{byte:02X}").as_str());
        }
    }
    return encoded;
}

/// Resolve dot segments in one path the way URL path normalization does.
fn remove_dot_segments(path: &str) -> String {
    let leading_slash: bool = path.starts_with('/');
    let trailing_slash: bool = path.ends_with('/')
        || path.ends_with("/.")
        || path.ends_with("/..")
        || path == "."
        || path == "..";
    // What: `Vec::new` makes an empty owned stack of path words.
    // Why:  `..` removes the previous word from this stack.
    let mut segments: Vec<&str> = Vec::new();
    for segment in path.split('/') {
        if segment.is_empty() || segment == "." {
            continue;
        }
        if segment == ".." {
            segments.truncate(segments.len().saturating_sub(1));
            continue;
        }
        segments.push(segment);
    }
    let joined: String = segments.join("/");
    // What: `String::new` makes the owned result buffer.
    // Why:  the leading slash, joined words and trailing slash are composed in order.
    let mut result: String = String::new();
    if leading_slash {
        result.push('/');
    }
    result.push_str(joined.as_str());
    if trailing_slash && !result.ends_with('/') && !result.is_empty() {
        result.push('/');
    }
    if result.is_empty() && leading_slash {
        result.push('/');
    }
    return result;
}

/// Decode percent escapes in one host and reject forbidden host characters.
fn decode_host(host: &str) -> Option<String> {
    // What: `Vec::new` makes an empty byte buffer for decoded host bytes.
    // Why:  percent escapes stand for bytes and are decoded before validation.
    let mut decoded: Vec<u8> = Vec::new();
    let bytes: &[u8] = host.as_bytes();
    let mut index: usize = 0;
    while index < bytes.len() {
        let byte: u8 = bytes[index];
        if byte == b'%' {
            if index + 2 >= bytes.len() {
                return None;
            }
            let high: Option<u8> = hex_value(bytes[index + 1]);
            let low: Option<u8> = hex_value(bytes[index + 2]);
            // What: `?` returns no answer when the two hexadecimal digits are absent or invalid.
            // Why:  a malformed percent escape makes the URL unparsable.
            let high_digit: u8 = high?;
            let low_digit: u8 = low?;
            decoded.push((high_digit << 4) | low_digit);
            index += 3;
            continue;
        }
        decoded.push(byte);
        index += 1;
    }
    // What: `String::from_utf8` checks the decoded bytes are UTF-8 and returns the owned text.
    // Why:  the host must be text for the forbidden-character check.
    let text: String = match String::from_utf8(decoded) {
        Ok(value) => value,
        Err(_) => return None,
    };
    if text.is_empty() {
        return None;
    }
    for character in text.chars() {
        if !character.is_ascii()
            || character <= ' '
            || matches!(
                character,
                '#' | '/' | ':' | '<' | '>' | '?' | '@' | '[' | '\\' | ']' | '^' | '|'
            )
        {
            return None;
        }
    }
    return Some(text);
}

/// Read one hexadecimal digit into its value from zero to fifteen.
fn hex_value(byte: u8) -> Option<u8> {
    if byte.is_ascii_digit() {
        // What: subtract the ASCII zero code to get the digit value.
        // Why:  URL percent escapes read both decimal and hexadecimal digits.
        return Some(byte - b'0');
    }
    if (b'a'..=b'f').contains(&byte) {
        return Some(byte - b'a' + 10);
    }
    if (b'A'..=b'F').contains(&byte) {
        return Some(byte - b'A' + 10);
    }
    return None;
}

/// Read the host and port words and build the hostname and host fields.
fn host_and_port(
    host_port: &str,
    special: bool,
    protocol: &str,
) -> Option<(String, String)> {
    if host_port.starts_with('[') {
        let close: usize = host_port.find(']')?;
        let bracketed: &str = &host_port[..=close];
        let after_close: &str = &host_port[close + 1..];
        let port_text: Option<&str> = if after_close.is_empty() {
            None
        } else {
            // What: `?` returns no answer when the colon before a port is absent.
            // Why:  only a colon may follow a bracketed host.
            let port_word: &str = after_close.strip_prefix(':')?;
            Some(port_word)
        };
        let inner: &str = &bracketed[1..bracketed.len() - 1];
        if inner.is_empty()
            || !inner
                .chars()
                .all(|character| {
                    return character.is_ascii_hexdigit()
                        || matches!(character, ':' | '.');
                })
        {
            return None;
        }
        let hostname: String = if special {
            bracketed.to_ascii_lowercase()
        } else {
            // What: `to_string` allocates the bracketed text for the owned hostname field.
            // Why:  non-special hostnames keep their original case.
            bracketed.to_string()
        };
        return build_host(hostname, port_text, special, protocol);
    }
    let (raw_host, port_text): (&str, Option<&str>) = match host_port.find(':') {
        Some(colon_at) => (
            &host_port[..colon_at],
            Some(&host_port[colon_at + 1..]),
        ),
        None => (host_port, None),
    };
    let kept: String = decode_host(raw_host)?;
    let hostname: String = if special {
        kept.to_ascii_lowercase()
    } else {
        kept
    };
    return build_host(hostname, port_text, special, protocol);
}

/// Validate the optional port and build the hostname and host pair.
fn build_host(
    hostname: String,
    port_text: Option<&str>,
    special: bool,
    protocol: &str,
) -> Option<(String, String)> {
    if hostname.is_empty() {
        return None;
    }
    // What: `let mut` keeps the optional normalized port number.
    // Why:  an empty port word is omitted and a number is kept for the host field.
    let mut port_number: Option<u32> = None;
    if let Some(port_word) = port_text
        && !port_word.is_empty()
    {
        if !port_word.bytes().all(|byte| {
            return byte.is_ascii_digit();
        }) {
            return None;
        }
        // What: `parse` reads the decimal port number as a 32-bit unsigned integer.
        // Why:  ports are compared with 65535 and with the default scheme ports.
        let parsed_port: u32 = port_word.parse().ok()?;
        if parsed_port > 65535 {
            return None;
        }
        port_number = Some(parsed_port);
    }
    // What: `let mut` starts the host field as the hostname alone.
    // Why:  a default or absent port adds no colon text.
    let mut host: String = hostname.clone();
    if let Some(number) = port_number {
        let default_port: Option<u32> = if special && protocol == "http:" {
            Some(80)
        } else if special && protocol == "https:" {
            Some(443)
        } else {
            None
        };
        if default_port != Some(number) {
            host.push(':');
            host.push_str(number.to_string().as_str());
        }
    }
    return Some((hostname, host));
}

/// Parse one URL text into the subset of parts the address code reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parsed = URL.canParse(text) ? new URL(text) : undefined;
/// ```
pub fn parse_url(raw: &str) -> Option<ParsedWebUrl> {
    // What: `filter` and `collect` remove ASCII tab and line breaks in one pass.
    // Why:  URL parsing ignores those characters before reading the scheme and host.
    let cleaned: String = raw
        .chars()
        .filter(|character| {
            return *character != '\t' && *character != '\n' && *character != '\r';
        })
        .collect();
    // What: `trim_matches` drops control characters and spaces at both ends.
    // Why:  the URL parser ignores surrounding C0 controls and spaces.
    let text: &str = cleaned.trim_matches(|character: char| {
        return character <= ' ';
    });
    let colon_index: usize = text.find(':')?;
    let scheme_text: &str = &text[..colon_index];
    // What: `chars` and `next` read the first scheme character.
    // Why:  a scheme must start with an ASCII letter.
    let mut scheme_characters = scheme_text.chars();
    let first_character: char = scheme_characters.next()?;
    if !first_character.is_ascii_alphabetic() {
        return None;
    }
    if !scheme_characters
        .all(|character| {
            return character.is_ascii_alphanumeric() || matches!(character, '+' | '-' | '.');
        })
    {
        return None;
    }
    // What: `format!` builds the lowercase protocol with its colon.
    // Why:  every comparison uses the colon-suffixed spelling Node returns.
    let protocol: String = format!("{}:", scheme_text.to_ascii_lowercase());
    let special: bool = protocol == "http:" || protocol == "https:";
    let supported: bool = special || protocol == "ssh:" || protocol == "git:";
    if !supported {
        return None;
    }
    let rest: &str = &text[colon_index + 1..];
    // What: `(authority, marker)` separates the authority words from the path, query and fragment.
    // Why:  HTTP and HTTPS skip any number of leading slashes, while SSH and Git require two.
    let (authority_part, marker): (&str, &str) = if special {
        let start: usize = rest
            .find(|character: char| {
                return character != '/' && character != '\\';
            })
            .unwrap_or(rest.len());
        let after_slashes: &str = &rest[start..];
        let end: usize = after_slashes
            .find(|character: char| {
                return character == '/'
                    || character == '\\'
                    || character == '?'
                    || character == '#';
            })
            .unwrap_or(after_slashes.len());
        (&after_slashes[..end], &after_slashes[end..])
    } else {
        if !rest.starts_with("//") {
            return None;
        }
        let after_slashes: &str = &rest[2..];
        let end: usize = after_slashes
            .find(|character: char| {
                return character == '/' || character == '?' || character == '#';
            })
            .unwrap_or(after_slashes.len());
        (&after_slashes[..end], &after_slashes[end..])
    };
    // What: `rfind` finds the last at sign that ends userinfo in the authority.
    // Why:  credentials before it are dropped from the host, even when they hold another at sign.
    let host_port: &str = match authority_part.rfind('@') {
        Some(at_index) => &authority_part[at_index + 1..],
        None => authority_part,
    };
    let (hostname, host): (String, String) = host_and_port(host_port, special, protocol.as_str())?;
    let raw_path: &str = match marker.find(['?', '#']) {
        Some(index) => &marker[..index],
        None => marker,
    };
    let pathname: String = if special {
        let encoded: String = if raw_path.is_empty() {
            // What: `to_string` allocates the root path for an empty special-scheme path.
            // Why:  HTTP and HTTPS URLs always have `/` as their pathname when none was written.
            "/".to_string()
        } else {
            encode_path(raw_path, true)
        };
        remove_dot_segments(encoded.as_str())
    } else if raw_path.is_empty() {
        // What: `String::new` gives the empty pathname of a non-special URL without a slash.
        // Why:  SSH and Git URLs keep an empty path instead of adding a root slash.
        String::new()
    } else {
        let encoded: String = encode_path(raw_path, false);
        remove_dot_segments(encoded.as_str())
    };
    return Some(ParsedWebUrl {
        protocol,
        hostname,
        host,
        pathname,
    });
}
