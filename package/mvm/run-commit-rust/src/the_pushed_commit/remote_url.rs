//! The anonymous remote URL of a configured URL,
//! and the push command a refusal names.
//!
//! This file replaces the URL and push-command parts of
//! `package/mvm/cli/src/backend/run-commit/commit-remote.ts`.
//! The host and path cuts are in its two sibling files on hosts.

/// Import the trimming,
/// slash cut and host parsing this file builds on.
/// What:
///     `js_trim` cuts JavaScript whitespace,
///     `without_leading_slashes_of` drops a path's leading slashes,
///     and `parse_authority` reads a host and its port.
///     Their siblings are the text cuts of the same file,
///     which this file does not need beyond those two.
/// Why:
///     The anonymous URL is made of a trimmed configured URL,
///     an authority split at its last at sign,
///     and a path written as the URL standard writes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // new URL(trimmed) gives hostname, host, pathname, protocol.
/// ```
use crate::the_pushed_commit::text_and_hashes::{
    js_trim,
    without_leading_slashes_of,
};
/// Import the authority parser from the host file.
/// What:
///     `parse_authority` splits one authority into the host as the URL
///     writes it and the port it named.
///     Its sibling is the punycode writer,
///     which only the host parser calls.
/// Why:
///     An ssh or git port is dropped and an http or https port kept,
///     so both parts are needed here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // parsed.host and parsed.hostname
/// ```
use crate::the_pushed_commit::url_host_address::parse_authority;

/// A remote URL the machine can fetch with no credential,
/// or the refusal of one it cannot.
/// What:
///     `AnonymousRemoteUrl` is one of two shapes:
///     `Anonymous` holds the rewritten URL,
///     and `Refused` says the URL is local or of an unsupported scheme.
///     Its siblings are a plain `String` with an empty refusal,
///     which cannot tell a refused URL from a URL that is textually empty.
/// Why:
///     Today's program answers that union,
///     and a caller tells a refusal from a URL without checking its text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AnonymousRemoteUrl = { kind: 'anonymous'; url: string } | { kind: 'refused' };
/// ```
pub enum AnonymousRemoteUrl {
    /// What:
    ///     `Anonymous` is the arm holding a URL the machine can fetch.
    ///     Its sibling is `Refused`,
    ///     which holds no URL.
    /// Why:
    ///     The caller builds the refusal and the fetch from this URL.
    Anonymous {
        /// What:
        ///     `url` owns the rewritten URL without credentials,
        ///     query or fragment.
        /// Why:
        ///     The caller hands it to the machine and to the commit fetch.
        url: String,
    },
    /// What:
    ///     `Refused` is the arm saying the configured URL cannot be fetched anonymously.
    ///     Its sibling is `Anonymous`,
    ///     which carries the rewritten URL.
    /// Why:
    ///     Today's program refuses a local path and a file URL with its own sentence.
    Refused,
}

/// Whether a host holds a character an scp-like host cannot.
/// What:
///     `fn is_no_scp_host_of(host: &str) -> bool` is true for an empty host
///     and for a host holding a space,
/// tab,
/// slash,
/// colon or at sign.
///     Its sibling is a host with other characters,
///     which an scp-like URL may name.
/// Why:
///     Today's program reads the text before the colon as a host only when
///     it passes this test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isNoScpHostOf(host: string): boolean { ... }
/// ```
fn is_no_scp_host_of(host: &str) -> bool {
    // What: `host.is_empty()` is true for the empty host.
    // Why:  an empty host names no machine to fetch from.
    if host.is_empty() {
        return true;
    }
    // What: `.chars()` borrows each whole character in order.
    // Why:  each character is tested against the forbidden set.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const character of host) { ... }
    // ```
    for character in host.chars() {
        // What: `matches!` answers whether the character is one of the five.
        // Why:  a space, tab, slash, colon or at sign cannot stand in a host.
        if matches!(character, ' ' | '\t' | '/' | ':' | '@') {
            return true;
        }
    }
    // What: `return false` answers that the host may stand in an scp-like URL.
    // Why:  the caller then builds the HTTPS URL from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return false;
    // ```
    return false;
}

/// The host and path of an scp-like Git URL,
/// or nothing when the text is not one.
/// What:
///     `fn scp_parts_of(text: &str) -> Option<(&str, &str)>` borrows
///     the host before the first colon and the path after it,
///     with every leading slash removed from the path.
///     Its sibling is an `Option<String>`,
///     which would copy text the caller already owns.
/// Why:
///     An scp-like remote such as `git@example.invalid:owner/repo.git`
///     is rewritten to an HTTPS URL from these two parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scpPartsOf(text: string): { kind: 'scp'; path: string } | { kind: 'not-scp' } { ... }
/// ```
fn scp_parts_of(text: &str) -> Option<(&str, &str)> {
    // What: `text.find(':')` is the byte place of the first colon, if any.
    // Why:  the colon separates the optional account and host from the path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const colon = text.indexOf(':');
    // ```
    let colon: usize = match text.find(':') {
        // What: `Some(index)` unwraps the place of the colon.
        // Why:  the host is the text before that place.
        Some(index) => index,
        // What: `None` is the arm for a text with no colon.
        // Why:  a text with no colon cannot be an scp-like URL.
        None => return None,
    };
    // What: `colon == 0` means the colon stands first.
    // Why:  then the host is empty and the text is not scp-like.
    if colon == 0 {
        return None;
    }
    // What: `&text[..colon]` borrows the part before the colon,
    //       which holds an optional account and the host.
    // Why:  the host stands after the account's at sign, if there is one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const before = text.slice(0, colon);
    // ```
    let before: &str = &text[..colon];
    // What: `before.rfind('@')` is the byte place of the last at sign, if any.
    // Why:  today's program keeps the host after the last at sign.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = before.lastIndexOf('@');
    // ```
    let host: &str = match before.rfind('@') {
        // What: `Some(index)` unwraps the last at sign's place.
        // Why:  the host starts right after it.
        Some(index) => &before[index + 1..],
        // What: `None` is the arm for no at sign.
        // Why:  then the whole part before the colon is the host.
        None => before,
    };
    // What: `is_no_scp_host_of(host)` tests the host's characters.
    // Why:  a host with whitespace or a separator is no scp-like host.
    if is_no_scp_host_of(host) {
        return None;
    }
    // What: `without_leading_slashes_of(&text[colon + 1..])` borrows the path
    //       without its leading slashes.
    // Why:  the caller joins it to the host with one slash.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = withoutLeadingSlashesOf(text.slice(colon + 1));
    // ```
    let path: &str = without_leading_slashes_of(&text[colon + 1..]);
    // What: `path.is_empty()` is true when every character after the colon is a slash or nothing.
    // Why:  an empty path names no repository.
    if path.is_empty() {
        return None;
    }
    // What: `return Some((host, path))` answers the borrowed host and path together.
    // Why:  both parts make the rewritten URL.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'scp', host, path };
    // ```
    return Some((host, path));
}

/// The scheme of a URL text and the text after its colon.
/// What:
///     `fn scheme_split(text: &str) -> Option<(&str, &str)>` borrows the
///     leading scheme letters,
/// digits,
/// signs and dots before the first colon.
///     Its sibling is text with no scheme,
///     which `new URL` without a base refuses.
/// Why:
///     Only an http,
/// https,
/// ssh or git scheme is rewritten here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // URL.canParse(trimmed) with new URL(trimmed).protocol
/// ```
fn scheme_split(text: &str) -> Option<(&str, &str)> {
    // What: `text.find(':')` is the byte place of the first colon.
    // Why:  a scheme stands before the first colon.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const colon = text.indexOf(':');
    // ```
    let colon: usize = match text.find(':') {
        // What: `Some(index)` unwraps the colon's place.
        // Why:  the scheme is the text before it.
        Some(index) => index,
        // What: `None` is the arm for a text with no colon.
        // Why:  a text with no colon has no scheme.
        None => return None,
    };
    // What: `&text[..colon]` borrows the candidate scheme.
    // Why:  its characters decide whether it is a scheme.
    let candidate: &str = &text[..colon];
    // What: `candidate.is_empty()` names a colon standing first.
    // Why:  an empty scheme makes `new URL` refuse to parse the text.
    if candidate.is_empty() {
        return None;
    }
    // What: `.chars().enumerate()` gives each scheme character and its place.
    // Why:  the first character must be a letter and the rest scheme characters.
    for (index, character) in candidate.chars().enumerate() {
        // What: `index == 0` chooses the letter test for the first character.
        // Why:  later characters may be digits, signs or dots as well.
        let allowed: bool = if index == 0 {
            character.is_ascii_alphabetic()
        } else {
            character.is_ascii_alphanumeric()
                || character == '+'
                || character == '-'
                || character == '.'
        };
        // What: `!allowed` rejects a character the scheme allows nowhere.
        // Why:  such a text is no URL with a scheme.
        if !allowed {
            return None;
        }
    }
    // What: `return Some((candidate, &text[colon + 1..]))` answers both borrowed parts.
    // Why:  the caller matches the scheme and parses what stands after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { scheme: candidate.toLowerCase(), rest: text.slice(colon + 1) };
    // ```
    return Some((candidate, &text[colon + 1..]));
}

/// The text of a URL with leading and trailing C0 controls or spaces cut,
/// and every tab,
/// line feed and carriage return removed.
/// What:
///     `fn url_input_of(text: &str) -> String` borrows nothing,
///     because a tab may stand in the middle of the text.
///     Its sibling is the JavaScript-trimmed text,
///     which keeps a leading null byte that the URL parser cuts.
/// Why:
///     A URL parser removes those bytes before it reads the scheme,
///     as `new URL` does in today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the URL parser's own input cleaning
/// ```
fn url_input_of(text: &str) -> String {
    // What: `.trim_matches(|c: char| c <= ' ')` cuts leading and trailing
    //       C0 controls and spaces.
    // Why:  the URL standard starts by removing that much from both ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trimmed = text.replace(/^[\u0000-\u0020]+|[\u0000-\u0020]+$/g, '');
    // ```
    let edged: &str = text.trim_matches(|character: char| character <= ' ');
    // What: `.chars().filter(...)` drops every tab, line feed and carriage return,
    //       and `.collect()` builds the owned text.
    // Why:  the URL standard removes those three everywhere before parsing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return edged.replace(/[\t\n\r]/g, '');
    // ```
    return edged
        .chars()
        .filter(|character| !matches!(character, '\t' | '\n' | '\r'))
        .collect();
}

/// One path segment as the URL standard writes it.
/// What:
///     `fn encode_path_segment(segment: &str) -> String` keeps printable
///     ASCII except space,
/// quote,
/// `#`,
/// `<`,
/// `>`,
/// `?`,
/// backtick,
/// `^`,
/// `{` and `}`,
///     and percent-encodes every other byte of the UTF-8 text in uppercase hex.
///     Its siblings are a segment kept as given,
///     which would let a space or a caret stand in the rewritten URL,
///     and an earlier percent escape,
/// which is kept character for character.
/// Why:
///     The URL standard writes a path with those escapes,
///     and today's program returns the written path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // new URL(trimmed).pathname
/// ```
fn encode_path_segment(segment: &str) -> String {
    // What: `String::new()` is the owned output holding nothing yet.
    // Why:  each byte of the segment is kept or escaped into it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let output = '';
    // ```
    let mut output: String = String::new();
    // What: `.bytes()` walks each byte of the UTF-8 text.
    // Why:  an escape is written per byte, and a non-ASCII character takes several.
    for byte in segment.bytes() {
        // What: `byte` needs an escape when it is a control byte,
        //       is DEL or above, or is one of the listed characters.
        // Why:  those bytes are the URL standard's path percent-encode set.
        let escaped: bool = byte < 0x20
            || byte > 0x7E
            || matches!(
                byte,
                b' ' | b'"' | b'#' | b'<' | b'>' | b'?' | b'`' | b'^' | b'{' | b'}'
            );
        // What: `if escaped` chooses between an escape and the byte itself.
        // Why:  an escape reads `%XX` and a kept byte reads as its character.
        if escaped {
            // What: `format!("%{byte:02X}")` writes one uppercase percent escape.
            // Why:  the URL standard writes escapes in uppercase hexadecimal.
            output.push_str(format!("%{byte:02X}").as_str());
        } else {
            // What: `byte as char` turns a printable ASCII byte into its character.
            // Why:  such a byte stands in the URL as given.
            output.push(byte as char);
        }
    }
    // What: `return output` answers the written segment.
    // Why:  dot segments were already read from the unwritten segment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return output;
    // ```
    return output;
}

/// Whether one path segment is a double-dot segment.
/// What:
///     `fn is_double_dot(segment: &str) -> bool` is true for `..`,
///     `.%2e`,
/// `%2e.` and `%2e%2e`,
/// with the percent form in either letter case.
///     Its sibling is a single-dot segment,
///     which does not step back a folder.
/// Why:
///     The URL standard reads all four spellings as stepping back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isDoubleDot(segment: string): boolean { ... }
/// ```
fn is_double_dot(segment: &str) -> bool {
    // What: `segment.eq_ignore_ascii_case("..")` reads the plain spelling.
    // Why:  a segment of two dots steps back one folder.
    if segment.eq_ignore_ascii_case("..") {
        return true;
    }
    // What: `.to_ascii_lowercase()` spells the percent escapes in lowercase.
    // Why:  `%2E` and `%2e` are the same escape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lowered = segment.toLowerCase();
    // ```
    let lowered: String = segment.to_ascii_lowercase();
    // What: `matches!(lowered.as_str(), ".%2e" | "%2e." | "%2e%2e")` reads the three percent spellings.
    // Why:  the URL standard treats each as a double-dot segment.
    return matches!(lowered.as_str(), ".%2e" | "%2e." | "%2e%2e");
}

/// Whether one path segment is a single-dot segment.
/// What:
///     `fn is_single_dot(segment: &str) -> bool` is true for `.`
///     and for `%2e` in either letter case.
///     Its sibling is a double-dot segment,
///     which steps back a folder rather than staying.
/// Why:
///     The URL standard reads both spellings as staying in the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isSingleDot(segment: string): boolean { ... }
/// ```
fn is_single_dot(segment: &str) -> bool {
    // What: `.eq_ignore_ascii_case` reads `.` or `%2e` in either letter case.
    // Why:  the URL standard treats `%2E` as it treats `%2e`.
    return segment.eq_ignore_ascii_case(".")
        || segment.eq_ignore_ascii_case("%2e");
}

/// One path written as the URL standard writes it.
/// What:
///     `fn url_pathname_of(raw_path: &str, special: bool) -> String` splits
///     the path at slashes (and backslashes for a special scheme),
///     resolves dot and double-dot segments,
///     writes each other segment with its escapes,
///     and answers the path with one leading slash.
///     Its sibling is the path as given,
///     which keeps `..` segments and raw spaces the URL standard removes.
/// Why:
///     Today's program returns `new URL(...).pathname`,
///     where `..` segments are already resolved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // new URL(trimmed).pathname
/// ```
fn url_pathname_of(
    raw_path: &str,
    special: bool,
) -> String {
    // What: `Vec::new()` is the written segments holding nothing yet.
    // Why:  each segment joins it in order, unless it is a dot segment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = [];
    // ```
    let mut output: Vec<String> = Vec::new();
    // What: `raw_path.split('/')` yields each segment and the empty ones between slashes.
    // Why:  an empty segment stands for its slash, so `//` stays `//`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const segments = rawPath.split(/[\\/]/);
    // ```
    let mut segments: Vec<&str> = Vec::new();
    // What: `.split('/')` yields the slash-separated pieces first.
    // Why:  a special scheme then also splits each piece at its backslashes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const piece of rawPath.split('/')) { ... }
    // ```
    for piece in raw_path.split('/') {
        // What: `special` chooses whether backslashes also separate.
        // Why:  only a special scheme treats a backslash as a slash.
        if special {
            // What: `.split('\\')` cuts the piece at its backslashes.
            // Why:  each backslash stands for a slash in a special URL.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // segments.push(...piece.split('\\'));
            // ```
            for inner in piece.split('\\') {
                segments.push(inner);
            }
        } else {
            segments.push(piece);
        }
    }
    // What: `.is_empty()` is true for the piece before the leading slash.
    // Why:  that piece is not a segment of the path.
    if segments.first() == Some(&"") {
        segments.remove(0);
    }
    // What: `segments.len()` counts the segments to resolve.
    // Why:  the last segment is read differently from the ones before it.
    let total: usize = segments.len();
    // What: `.iter().enumerate()` gives each segment and its place.
    // Why:  only the last segment's dot reading adds a trailing slash.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // segments.forEach((segment, index) => { ... });
    // ```
    for (index, segment) in segments.iter().enumerate() {
        // What: `index + 1 == total` names the last segment.
        // Why:  a trailing dot segment leaves a trailing slash.
        let is_last: bool = index + 1 == total;
        // What: `is_double_dot(segment)` reads a segment stepping back.
        // Why:  it removes the segment before it instead of joining the path.
        if is_double_dot(segment) {
            // What: `.pop()` removes the written segment before it, if any.
            // Why:  stepping back leaves the folder the path was in.
            output.pop();
            // What: `is_last` adds an empty segment for a trailing slash.
            // Why:  `/a/..` writes as `/`, not as nothing.
            if is_last {
                output.push(String::new());
            }
            continue;
        }
        // What: `is_single_dot(segment)` reads a segment staying in place.
        // Why:  it adds nothing except a trailing slash when last.
        if is_single_dot(segment) {
            // What: `is_last` adds an empty segment for a trailing slash.
            // Why:  `/a/.` writes as `/a/`.
            if is_last {
                output.push(String::new());
            }
            continue;
        }
        // What: `encode_path_segment(segment)` writes an ordinary segment.
        // Why:  its escapes and characters stand in the pathname.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // output.push(encodePathSegment(segment));
        // ```
        output.push(encode_path_segment(segment));
    }
    // What: `format!("/{}", output.join("/"))` writes the path with its leading slash.
    // Why:  a URL pathname with an authority starts with a slash.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return '/' + output.join('/');
    // ```
    return format!("/{}", output.join("/"));
}

/// The anonymous URL of a configured remote,
/// with userinfo,
/// query and fragment removed.
/// What:
///     `fn anonymous_remote_url_of(url: &str) -> AnonymousRemoteUrl`
///     rewrites an scp-like,
/// ssh or git URL to HTTPS and an http URL to http,
///     drops a non-default http or https port never,
/// and drops an ssh or git port always,
///     and answers `Refused` for a local path,
/// a file URL,
/// an empty text,
///     and every other scheme.
///     Its sibling is the configured URL as given,
///     which may carry credentials a machine must never receive.
/// Why:
///     The machine fetches the commit from this URL with no sign-in,
///     so it must hold no credential.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anonymousRemoteUrlOf(url: string): AnonymousRemoteUrl { ... }
/// ```
pub fn anonymous_remote_url_of(url: &str) -> AnonymousRemoteUrl {
    // What: `js_trim(url)` borrows the URL without surrounding whitespace.
    // Why:  today's program trims the configured URL first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trimmed = url.trim();
    // ```
    let trimmed: &str = js_trim(url);
    // What: `trimmed.is_empty()` is true for an empty configured URL.
    // Why:  an empty URL names no remote.
    if trimmed.is_empty() {
        // What: `return AnonymousRemoteUrl::Refused` answers the refusal arm.
        // Why:  the caller names the remote in its refusal sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'refused' };
        // ```
        return AnonymousRemoteUrl::Refused;
    }
    // What: `!trimmed.contains("://")` is true when no scheme separator stands.
    // Why:  only then can the text be an scp-like URL.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!trimmed.includes('://')) { ... }
    // ```
    if !trimmed.contains("://") {
        // What: `scp_parts_of(trimmed)` reads the host and path, if it is scp-like.
        // Why:  an scp-like URL is rewritten without parsing it as a URL.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const scp = scpPartsOf(trimmed);
        // ```
        match scp_parts_of(trimmed) {
            // What: `Some((host, path))` unwraps the scp-like host and path.
            // Why:  the HTTPS URL is built from both.
            Some((host, path)) => {
                // What: `format!(...)` builds the owned HTTPS URL.
                // Why:  the machine fetches it with no sign-in.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { kind: 'anonymous', url: `https://${host}/${scp.path}` };
                // ```
                return AnonymousRemoteUrl::Anonymous {
                    url: format!("https://{host}/{path}"),
                };
            }
            // What: `None` is the arm for a text that is no scp-like URL.
            // Why:  a local path such as `/work/repo` is refused.
            None => return AnonymousRemoteUrl::Refused,
        }
    }
    // What: `url_input_of(trimmed)` cleans the text as a URL parser cleans it.
    // Why:  tabs and line endings inside the text are removed before parsing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!URL.canParse(trimmed)) return { kind: 'refused' };
    // ```
    let cleaned: String = url_input_of(trimmed);
    // What: `scheme_split(cleaned.as_str())` reads the scheme and what follows it.
    // Why:  an unsupported scheme is refused, as today's program refuses it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed = new URL(trimmed);
    // ```
    let (scheme_text, rest): (&str, &str) =
        match scheme_split(cleaned.as_str()) {
            // What: `Some((scheme, rest))` unwraps the scheme and the rest.
            // Why:  the scheme decides the rewrite below.
            Some((scheme, rest)) => (scheme, rest),
            // What: `None` is the arm for a text with no scheme.
            // Why:  `new URL` would refuse to parse it.
            None => return AnonymousRemoteUrl::Refused,
        };
    // What: `.to_ascii_lowercase()` spells the scheme in lowercase.
    // Why:  a scheme is case-insensitive, and the URL standard writes it lowercase.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const protocol = parsed.protocol;
    // ```
    let scheme: String = scheme_text.to_ascii_lowercase();
    // What: `matches!(...)` tests the four schemes today's program rewrites.
    // Why:  a file URL and every other scheme are refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const isHttp = protocol === 'http:' || protocol === 'https:';
    // const isSshOrGit = protocol === 'ssh:' || protocol === 'git:';
    // ```
    let special: bool = matches!(scheme.as_str(), "http" | "https");
    // What: `is_http` is the rewritten scheme when the configured one is http.
    // Why:  an http URL stays http, and every other rewritten scheme becomes https.
    let is_http: bool = scheme == "http";
    // What: `!special && scheme != "ssh" && scheme != "git"` names a refused scheme.
    // Why:  only http, https, ssh and git can be fetched anonymously here.
    if !special && scheme != "ssh" && scheme != "git" {
        return AnonymousRemoteUrl::Refused;
    }
    // What: `rest.strip_prefix("//")` reads the authority slashes.
    // Why:  a URL with an authority stands its slashes after the colon.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // the // after the scheme in new URL(trimmed)
    // ```
    let after_slashes: &str = match rest.strip_prefix("//") {
        // What: `Some(after)` unwraps the text after the slashes.
        // Why:  the authority stands there.
        Some(after) => after,
        // What: `None` is the arm for no slashes after the colon.
        // Why:  the URL then has no host to fetch from.
        None => return AnonymousRemoteUrl::Refused,
    };
    // What: `.trim_start_matches(...)` skips each further slash or backslash,
    //       only for a special scheme.
    // Why:  the URL standard ignores the slashes before a special host.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // special-authority-ignore-slashes state
    // ```
    let authority_text: &str = if special {
        after_slashes.trim_start_matches(|character: char| {
            return character == '/' || character == '\\';
        })
    } else {
        after_slashes
    };
    // What: `.find(...)` is the place where the authority ends.
    // Why:  a slash, question mark or hash ends it, and a backslash too for a special scheme.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const authorityEnd = authorityText.search(/[/?#]/);
    // ```
    let authority_end: usize = authority_text
        .find(|character: char| {
            return character == '/'
                || character == '?'
                || character == '#'
                || (special && character == '\\');
        })
        .unwrap_or(authority_text.len());
    // What: `&authority_text[..authority_end]` borrows the authority, with any account in it.
    // Why:  the part after the last at sign is the host and port.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const authority = authorityText.slice(0, authorityEnd);
    // ```
    let authority: &str = &authority_text[..authority_end];
    // What: `&authority_text[authority_end..]` borrows the path and what follows it.
    // Why:  the pathname is read from it, without its query or fragment.
    let after_authority: &str = &authority_text[authority_end..];
    // What: `authority.rfind('@')` is the place of the last at sign, if any.
    // Why:  the host stands after it, and an earlier at sign is account text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = authority.lastIndexOf('@');
    // ```
    let host_port: &str = match authority.rfind('@') {
        // What: `Some(index)` unwraps the last at sign's place.
        // Why:  the host and port stand after it.
        Some(index) => &authority[index + 1..],
        // What: `None` is the arm for no account text.
        // Why:  then the whole authority is the host and port.
        None => authority,
    };
    // What: `parse_authority(host_port, special)` reads the host and port.
    // Why:  a bad host or port refuses the URL.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsedHost = parseAuthority(hostPort, special);
    // ```
    let parsed: crate::the_pushed_commit::url_host_address::Authority =
        match parse_authority(host_port, special) {
            // What: `Some(authority)` unwraps the parsed authority.
            // Why:  its host and port make the rewritten URL.
            Some(authority) => authority,
            // What: `None` is the arm for a refused host or port.
            // Why:  the whole URL is then refused.
            None => return AnonymousRemoteUrl::Refused,
        };
    // What: `raw_path` is the text after the authority, cut at its query or fragment.
    // Why:  only the pathname stands in the rewritten URL.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pathname = parsed.pathname;
    // ```
    let raw_path: &str = {
        // What: `.find('?')` and `.find('#')` name where the path ends.
        // Why:  a query or fragment never stands in the rewritten URL.
        let query_end: usize = after_authority.find('?').unwrap_or(after_authority.len());
        let fragment_end: usize =
            after_authority.find('#').unwrap_or(after_authority.len());
        // What: `query_end.min(fragment_end)` ends the path at the earlier of the two.
        // Why:  whichever stands first ends the pathname.
        let end: usize = query_end.min(fragment_end);
        &after_authority[..end]
    };
    // What: `special` always writes a pathname, so an empty one reads as `/`.
    // Why:  a special URL with no path has pathname `/`, which today's program refuses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pathname = special ? (rawPath === '' ? '/' : urlPathnameOf(rawPath, true)) : ...;
    // ```
    let pathname: String = if special && raw_path.is_empty() {
        String::from("/")
    } else if raw_path.is_empty() {
        String::new()
    } else {
        url_pathname_of(raw_path, special)
    };
    // What: `parsed.host.is_empty() || pathname == "/"` names the refused case.
    // Why:  an empty authority or a pathname of only a slash names no repository.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (authority.length === 0 || parsed.pathname === '/') return { kind: 'refused' };
    // ```
    if parsed.host().is_empty() || pathname == "/" {
        return AnonymousRemoteUrl::Refused;
    }
    // What: `parsed.authority_for(is_http, special)` writes the authority as today's does.
    // Why:  an ssh or git port is dropped, a default http or https port is dropped,
    //       and any other http or https port stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const authority = isHttp ? parsed.host : parsed.hostname;
    // ```
    let authority_out: String = parsed.authority_for(is_http, special);
    // What: `format!(...)` builds the owned rewritten URL.
    // Why:  the caller hands it to the machine without its credentials.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'anonymous', url: `${scheme}//${authority}${parsed.pathname}` };
    // ```
    return AnonymousRemoteUrl::Anonymous {
        url: format!(
            "{}//{}{}",
            if is_http { "http:" } else { "https:" },
            authority_out,
            pathname
        ),
    };
}

/// The command a person runs to push the commit.
/// What:
///     `fn push_command_of(remote: &str, commit: &str, branch: &str) -> String`
///     names `git push <remote> <branch>` when a branch is given,
///     and a refspec onto a new `run-commit-<commit>` branch otherwise.
///     Its sibling is a plain branch push,
///     which a commit no local branch holds cannot use.
/// Why:
///     A refusal tells the person the exact command that pushes its commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pushCommandOf({ remote, commit, branch }): string { ... }
/// ```
pub fn push_command_of(
    remote: &str,
    commit: &str,
    branch: &str,
) -> String {
    // What: `branch.is_empty()` is true when no branch names the push.
    // Why:  the push then names the commit's own refspec.
    if branch.is_empty() {
        // What: `format!(...)` builds the owned push command with the refspec.
        // Why:  the person can run it as written.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `git push ${remote} ${commit}:refs/heads/run-commit-${commit}`;
        // ```
        return format!("git push {remote} {commit}:refs/heads/run-commit-{commit}");
    }
    // What: `format!(...)` builds the owned push command with the branch.
    // Why:  the person can run it as written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `git push ${remote} ${branch}`;
    // ```
    return format!("git push {remote} {branch}");
}
