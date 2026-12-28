//! What:
//!  What pwsh reads differently from bash,
//!  zsh,
//!  ksh and fish in a word of a printed command,
//!  and the sentence a line gets when its command is not for pwsh.
//! Why:
//!  Some names have no spelling that all five shells read to the same bytes.
//!  Such a name is printed for the other four,
//!  and the person at a pwsh prompt is told what to type there instead.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! rememberFallback({ value: "a's$b", spelling }); // the quoter calls this
//! pwshNoteForLine(line); // "Not for pwsh; in pwsh type `'a''s$b'` instead."
//! ```

/// Whether a character is a C0 control,
/// DEL or a C1 control.
pub(super) fn is_control(character: char) -> bool {
    return character.is_control();
}

/// What:
///  Whether pwsh 7+ reads a character as a single quote.
/// Why:
///  pwsh's `IsSingleQuote` in `CharTraits.cs` at tag v7.7.1 accepts the plain apostrophe
///  and U+2018,
///  U+2019,
///  U+201A and U+201B,
///  and any of them can close a single-quoted string or must be doubled inside one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isPwshSingleQuote = (c: string): boolean => ["'", "\u2018", "\u2019", "\u201a", "\u201b"].includes(c);
/// ```
pub(super) fn is_pwsh_single_quote(character: char) -> bool {
    return matches!(
        character,
        '\'' | '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}'
    );
}

/// What:
///  Whether pwsh 7+ reads a character as a double quote.
/// Why:
///  pwsh's `IsDoubleQuote` in `CharTraits.cs` at tag v7.7.1 accepts the plain double quote
///  and U+201C,
///  U+201D and U+201E,
///  and any of them can close a double-quoted string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isPwshDoubleQuote = (c: string): boolean => ['"', '\u201c', '\u201d', '\u201e'].includes(c);
/// ```
pub(super) fn is_pwsh_double_quote(character: char) -> bool {
    return matches!(character, '"' | '\u{201C}' | '\u{201D}' | '\u{201E}');
}

/// What:
///  The spelling pwsh 7+ alone reads for a value that has no common spelling,
///  or nothing when pwsh cannot carry the value at all.
/// Why:
///  The person at pwsh is told what to type in place of the printed word.
///  pwsh's single-quoted string is literal and doubles each plain or typographic single quote,
///  so every printable UTF-8 text with a tab or line break has one;
///  a byte outside UTF-8 and a control other than those two have none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pwshSingleQuoted = (value: Buffer): string | undefined => {
///   const text = decodeUtf8(value); if (text === undefined || text === '--%') return undefined;
///   if ([...text].some((c) => c !== '\n' && c !== '\t' && isControl(c))) return undefined;
///   return `'${[...text].map((c) => isPwshSingleQuote(c) ? c + c : c).join('')}'`;
/// };
/// ```
fn pwsh_single_quoted_word(value: &[u8]) -> Option<String> {
    // What: the value as UTF-8 text, or nothing when a byte is not UTF-8.
    // Why:  pwsh hands a native program text, never a byte that is not UTF-8.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text: string; try { text = value.toString('utf8'); } catch { return undefined; }
    // ```
    let text: &str = match std::str::from_utf8(value) {
        Ok(decoded) => decoded,
        Err(_) => return None,
    };
    // What: whether the value is exactly pwsh's stop-parsing token.
    // Why:  pwsh drops a word that is `--%` even when it is quoted, so no spelling passes it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (text === '--%') return undefined;
    // ```
    if text == "--%" {
        return None;
    }
    for character in text.chars() {
        if character == '\n' || character == '\t' {
            continue;
        }
        if is_control(character) {
            return None;
        }
    }
    // What: the text inside one pair of single quotes, with every plain or typographic single quote doubled.
    // Why:  pwsh reads that as the value's own characters, with no expansion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quoted = [...text].map((c) => isPwshSingleQuote(c) ? c + c : c).join('');
    // return `'${quoted}'`;
    // ```
    let mut quoted: String = String::from("'");
    for character in text.chars() {
        if is_pwsh_single_quote(character) {
            quoted.push(character);
        }
        quoted.push(character);
    }
    quoted.push('\'');
    return Some(quoted);
}

/// What:
///  The most fallback spellings the process keeps.
/// Why:
///   A diagnostic line's sentence names the fallback words that line holds.
///  The wrapper's own messages name at most five paths before counting the rest
///  (`how_many_paths_a_message_names.rs`)
///  and one command line quotes at most three command words beside them
///  (`clearing_words` in `stale_ref_lock_message.rs`),
///  so sixteen holds every word a line of this program needs to name,
///  while bounding memory and search in a commit service that runs for days and meets many names.
///  A word quoted and never printed is dropped with the oldest words as newer ones arrive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FALLBACK_SPELLINGS_KEPT = 16;
/// ```
pub(super) const FALLBACK_SPELLINGS_KEPT: usize = 16;

/// What:
///  The fallback spellings this process has printed,
///  each with the spelling pwsh alone reads for the same bytes or nothing when pwsh cannot carry it.
/// Why:
///   A printed command line is built in many places,
///  and the final line a person reads adds one short sentence naming what to type in pwsh
///  when any word of it has no common spelling.
///  The registry lets that final line find the fallback words the quoter actually printed,
///  keeping only the newest words so a long-lived process does not grow without an end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fallbackSpellings = new Map<string, string | undefined>();
/// ```
static FALLBACK_SPELLINGS: std::sync::OnceLock<std::sync::Mutex<Vec<(String, Option<String>)>>> =
    std::sync::OnceLock::new();

/// What:
///  Remember one fallback spelling and the spelling pwsh alone reads for its value,
///  keeping only the newest `FALLBACK_SPELLINGS_KEPT` words.
/// Why:
///  The line writer reads the registry to say what the person at pwsh should type instead,
///  and the commit service runs for days,
///  so the list must not keep every name the process ever quoted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rememberFallback = (value: Buffer, spelling: string): void => {
///   fallbackSpellings.delete(spelling); fallbackSpellings.set(spelling, pwshSingleQuoted(value));
///   while (fallbackSpellings.size > FALLBACK_SPELLINGS_KEPT) fallbackSpellings.delete(fallbackSpellings.keys().next().value);
/// };
/// ```
pub(super) fn remember_fallback(
    value: &[u8],
    spelling: &str,
) {
    // What: the registry, made on the first fallback spelling.
    // Why:  no command that prints only common spellings starts a lock or keeps a list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const registry = fallbackSpellings; // already a Map here
    // ```
    let registry: &std::sync::Mutex<Vec<(String, Option<String>)>> =
        FALLBACK_SPELLINGS.get_or_init(|| return std::sync::Mutex::new(Vec::new()));
    // What: the list behind the lock, or the list a panicking holder left.
    // Why:  one panic while holding the lock must not make every later printed command fail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = registry; // JS has no poisoned lock
    // ```
    let mut entries = match registry.lock() {
        Ok(entries) => entries,
        Err(poisoned) => poisoned.into_inner(),
    };
    remember_fallback_in(&mut entries, value, spelling);
}

/// What:
///  Add one spelling and its pwsh word to a list,
///  moving a repeated spelling to the newest place and dropping the oldest beyond the bound.
/// Why:
///  The registry needs the newest words a line can name,
///  and a test can drive this list without the process-wide lock or other controls' words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rememberIn = (entries: [string, string?][], value: Buffer, spelling: string) => {
///   const at = entries.findIndex(([s]) => s === spelling); if (at >= 0) entries.splice(at, 1);
///   entries.push([spelling, pwshSingleQuoted(value)]);
///   while (entries.length > FALLBACK_SPELLINGS_KEPT) entries.shift();
/// };
/// ```
pub(super) fn remember_fallback_in(
    entries: &mut Vec<(String, Option<String>)>,
    value: &[u8],
    spelling: &str,
) {
    // What: drop an older copy of the same spelling, so the repeated word stands at the newest end.
    // Why:  a word written on the latest line must stay while the line is built, even if it was first seen days earlier.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = entries.findIndex(([s]) => s === spelling); if (at >= 0) entries.splice(at, 1);
    // ```
    if let Some(at) = entries.iter().position(|entry| return entry.0 == spelling) {
        entries.remove(at);
    }
    // What: the spelling and pwsh's own single-quoted word for the same bytes.
    // Why:  the line writer needs both, and the answer for a word outside UTF-8 is nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // entries.push([spelling, pwshSingleQuoted(value)]);
    // ```
    entries.push((String::from(spelling), pwsh_single_quoted_word(value)));
    // What: drop the oldest entries while the list holds more than a line can need.
    // Why:  the service lives for days and may write about many names, so memory and search stay bounded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (entries.length > FALLBACK_SPELLINGS_KEPT) entries.shift();
    // ```
    while entries.len() > FALLBACK_SPELLINGS_KEPT {
        entries.remove(0);
    }
}

/// What:
///  The one short sentence a printed line adds when it holds a fallback word,
///  naming what to type in pwsh instead,
///  or nothing when the line holds no fallback word or already states the sentence.
/// Why:
///   The four shells the printed command is for are bash,
///  zsh,
///  ksh and fish,
///  and pwsh reads the fallback spelling differently;
///  the person at pwsh reads which shell it is not for and the word to type there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pwshNoteForLine = (line: string): string | undefined => {
///   if (line.includes('Not for pwsh')) return undefined;
///   const found = [...fallbackSpellings].filter(([spelling]) => line.includes(spelling));
///   if (found.length === 0) return undefined;
///   if (found.some(([, word]) => word === undefined)) return 'Not for pwsh, which cannot pass this name.';
///   const words = [...new Set(found.map(([, word]) => word))].map((word) => `\`${word}\``).join(' or ');
///   return `Not for pwsh; in pwsh type ${words} instead.`;
/// };
/// ```
pub fn pwsh_note_for_line(line: &str) -> Option<String> {
    // What: whether the line already carries the sentence, so a second writer adds it once.
    // Why:  a line may pass through more than one writer, and the sentence is said once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (line.includes('Not for pwsh')) return undefined;
    // ```
    if line.contains("Not for pwsh") {
        return None;
    }
    // What: the registry, or nothing before any fallback spelling was printed.
    // Why:  a process that printed only common spellings has no fallback word to name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const registry = fallbackSpellings; if (registry === undefined) return undefined;
    // ```
    let registry = FALLBACK_SPELLINGS.get()?;
    // What: the registered spellings, or the list a panicking holder left.
    // Why:  a poisoned lock still holds every spelling the process printed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = registry;
    // ```
    let entries = match registry.lock() {
        Ok(entries) => entries,
        Err(poisoned) => poisoned.into_inner(),
    };
    // What: the spellings longest first, so a longer word is found before a word it contains.
    // Why:  one fallback spelling may be a prefix of another, and the longer one names the whole word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ordered = [...entries].sort((a, b) => b[0].length - a[0].length);
    // ```
    let mut ordered: Vec<&(String, Option<String>)> = entries.iter().collect();
    ordered.sort_by(|left, right| return right.0.len().cmp(&left.0.len()));
    // What: the line with each found spelling blanked out, so a shorter spelling inside it is not found again.
    // Why:  each fallback word is named once, and its own characters do not hide or repeat another word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let remaining = line;
    // ```
    let mut remaining: String = String::from(line);
    // What: the pwsh words to type, each once, in the order found.
    // Why:  the sentence names the replacement for every fallback word the line holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const replacements: string[] = [];
    // ```
    let mut replacements: Vec<String> = Vec::new();
    // What: whether one found fallback word has no spelling pwsh can carry.
    // Why:  the sentence then says pwsh cannot pass the name rather than naming a replacement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let impossible = false;
    // ```
    let mut impossible: bool = false;
    for entry in ordered {
        let spelling: &str = entry.0.as_str();
        // What: each place in the line this spelling still stands.
        // Why:  one command may name the same awkward path twice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (remaining.includes(spelling)) { ... }
        // ```
        while remaining.contains(spelling) {
            let Some(index) = remaining.find(spelling) else {
                break;
            };
            // What: the same length of spaces, so the found word cannot be found again.
            // Why:  a second scan of the shorter words must not match inside this one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // remaining = remaining.slice(0, index) + ' '.repeat(spelling.length) + remaining.slice(index + spelling.length);
            // ```
            let blank: String = " ".repeat(spelling.len());
            remaining.replace_range(index..index + spelling.len(), blank.as_str());
            match &entry.1 {
                Some(word) => {
                    if !replacements.contains(word) {
                        replacements.push(word.clone());
                    }
                }
                None => impossible = true,
            }
        }
    }
    if impossible {
        return Some(String::from("Not for pwsh, which cannot pass this name."));
    }
    if replacements.is_empty() {
        return None;
    }
    // What: each pwsh word in backticks, joined as alternatives.
    // Why:  the person reads the exact word to type in place of the printed one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = replacements.map((word) => `\`${word}\``).join(' or ');
    // ```
    let words: String = replacements
        .iter()
        .map(|word| return format!("`{word}`"))
        .collect::<Vec<String>>()
        .join(" or ");
    // What: the one sentence the printed line adds.
    // Why:  it states the command is not for pwsh and names what to type there instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `Not for pwsh; in pwsh type ${words} instead.`;
    // ```
    return Some(format!("Not for pwsh; in pwsh type {words} instead."));
}
