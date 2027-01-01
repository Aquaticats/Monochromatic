//! Where a Search term may begin inside a normalized name:
//! word separators,
//! starts at Chinese,
//! Japanese or Korean characters,
//! and the tier distinction between a word start and a CJK run.

/// What:
///      `pub(crate) fn is_apostrophe(character: char) -> bool`.
///  Tests whether a character is one of the apostrophes and single quotes a name may carry.
/// Why:
///       A name can open a word with an apostrophe or keep a contraction whole,
///  and normalization leaves the straight and curly apostrophes and the modifier letter apostrophe as themselves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isApostrophe = (c: string) =>
///   c === "'" || c === "’" || c === "‘" || c === "ʼ";
/// ```
pub(crate) fn is_apostrophe(character: char) -> bool {
    return matches!(character, '\'' | '\u{2019}' | '\u{2018}' | '\u{02BC}');
}

/// What:
///      `fn is_word_character(character: char) -> bool`.
///  Tests whether a character is a letter,
///  a digit or a combining mark that can stand right before an apostrophe in a word.
/// Why:
///       An apostrophe belongs to the word before it only when one of these comes right before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isWordCharacter = (c: string) =>
///   !isApostrophe(c) && /[\p{L}\p{N}\p{M}]/u.test(c);
/// ```
fn is_word_character(character: char) -> bool {
    // The modifier letter apostrophe is a letter by Unicode category, so it never acts as one here.
    if is_apostrophe(character) {
        return false;
    }
    // A letter, a digit or a combining mark is part of a word.
    return character.is_alphanumeric()
        || unicode_normalization::char::is_combining_mark(character);
}

/// What:
///      `pub(crate) fn is_word_separator(before: Option<char>, character: char) -> bool`.
///  Tests whether a character separates words inside a normalized name,
///  given the character right before it.
/// Why:
///       The matcher,
///  the index key extraction and the query bucket rule must agree on which characters separate words.
///  Every character that is no letter,
///  no digit and no mark separates words,
///  and an apostrophe belongs to the word before it only when a letter,
///  a digit or a mark stands right before it,
///  so `t` does not match inside `Don't` while `till` starts a word in `'Till I Collapse`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isWordSeparator = (before: string | undefined, c: string) =>
///   isApostrophe(c)
///     ? before === undefined || !isWordCharacter(before)
///     : !isWordCharacter(c);
/// ```
pub(crate) fn is_word_separator(
    before: Option<char>,
    character: char,
) -> bool {
    // An apostrophe belongs to the word before it when a letter, digit or mark stands right there.
    if is_apostrophe(character) {
        // An apostrophe at the start of a name has nothing before it, so it separates words.
        let Some(previous) = before else {
            return true;
        };
        // Any other character before it makes the apostrophe separate words.
        return !is_word_character(previous);
    }
    // Every other character separates words when it is no letter, no digit and no mark.
    return !is_word_character(character);
}

/// What:
///      `fn is_han(character: char) -> bool`.
///  Tests whether a character is a Han ideograph from the CJK blocks.
/// Why:
///       D197 lets a term begin at a Han character wherever it stands inside a name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isHan = (c: string) => /[\u3400-\u4DBF\u4E00-\u9FFF...]/u.test(c);
/// ```
fn is_han(character: char) -> bool {
    return matches!(
        character,
        '\u{3005}'..='\u{3007}'
            | '\u{3400}'..='\u{4DBF}'
            | '\u{4E00}'..='\u{9FFF}'
            | '\u{F900}'..='\u{FAFF}'
            | '\u{20000}'..='\u{2A6DF}'
            | '\u{2A700}'..='\u{2EBEF}'
            | '\u{2F800}'..='\u{2FA1F}'
            | '\u{30000}'..='\u{323AF}'
    );
}

/// What:
///      `fn is_hiragana(character: char) -> bool`.
///  Tests whether a character is Hiragana.
/// Why:
///       D197 lets a term begin at a Hiragana character wherever it stands inside a name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isHiragana = (c: string) => /[\u3041-\u3096\u309D-\u309F]/u.test(c);
/// ```
fn is_hiragana(character: char) -> bool {
    return matches!(
        character,
        '\u{3041}'..='\u{3096}' | '\u{309D}'..='\u{309F}' | '\u{1B001}'..='\u{1B11F}'
    );
}

/// What:
///      `fn is_katakana(character: char) -> bool`.
///  Tests whether a character is Katakana.
/// Why:
///       D197 lets a term begin at a Katakana character wherever it stands inside a name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isKatakana = (c: string) => /[\u30A1-\u30FA\u30FC-\u30FF...]/u.test(c);
/// ```
fn is_katakana(character: char) -> bool {
    return matches!(
        character,
        '\u{30A1}'..='\u{30FA}'
            | '\u{30FC}'..='\u{30FF}'
            | '\u{31F0}'..='\u{31FF}'
            | '\u{32D0}'..='\u{32FE}'
            | '\u{3300}'..='\u{3357}'
            | '\u{1B000}'..='\u{1B000}'
            | '\u{1B120}'..='\u{1B16F}'
            | '\u{FF66}'..='\u{FF9D}'
    );
}

/// What:
///      `fn is_hangul_leading_jamo(character: char) -> bool`.
///  Tests whether a character is a leading Hangul consonant jamo.
/// Why:
///       A Hangul syllable's vowel and trailing jamo follow its leading jamo after NFKD.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isHangulLeadingJamo = (c: string) => /[\u1100-\u115F\uA960-\uA97C]/u.test(c);
/// ```
fn is_hangul_leading_jamo(character: char) -> bool {
    return matches!(character, '\u{1100}'..='\u{115F}' | '\u{A960}'..='\u{A97C}');
}

/// What:
///      `fn is_hangul_vowel_jamo(character: char) -> bool`.
///  Tests whether a character is a Hangul vowel jamo.
/// Why:
///       A vowel jamo right after a leading jamo is the middle of a syllable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isHangulVowelJamo = (c: string) => /[\u1160-\u11A7\uD7B0-\uD7C6]/u.test(c);
/// ```
fn is_hangul_vowel_jamo(character: char) -> bool {
    return matches!(character, '\u{1160}'..='\u{11A7}' | '\u{D7B0}'..='\u{D7C6}');
}

/// What:
///      `fn is_hangul_trailing_jamo(character: char) -> bool`.
///  Tests whether a character is a trailing Hangul consonant jamo.
/// Why:
///       A trailing jamo right after a vowel jamo is the middle of a syllable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isHangulTrailingJamo = (c: string) => /[\u11A8-\u11FF\uD7CB-\uD7FB]/u.test(c);
/// ```
fn is_hangul_trailing_jamo(character: char) -> bool {
    return matches!(character, '\u{11A8}'..='\u{11FF}' | '\u{D7CB}'..='\u{D7FB}');
}

/// What:
///      `fn is_hangul_character(character: char) -> bool`.
///  Tests whether a character is a precomposed Hangul syllable or a Hangul jamo.
/// Why:
///       D197 lets a term begin at a Hangul character,
///  and a following letter or digit may begin after one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isHangulCharacter = (c: string) => /[\uAC00-\uD7A3\u1100-\u11FF...]/u.test(c);
/// ```
fn is_hangul_character(character: char) -> bool {
    return matches!(
        character,
        '\u{AC00}'..='\u{D7A3}'
            | '\u{1100}'..='\u{11FF}'
            | '\u{3131}'..='\u{318E}'
            | '\u{A960}'..='\u{A97C}'
            | '\u{D7B0}'..='\u{D7FB}'
            | '\u{FFA0}'..='\u{FFDC}'
    );
}

/// What:
///      `fn is_cjk_character(character: char) -> bool`.
///  Tests whether a character is Han,
///  Hiragana,
///  Katakana or Hangul.
/// Why:
///       D197 names those four scripts as the ones where a term may begin anywhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isCjkCharacter = (c: string) => isHan(c) || isHiragana(c) || isKatakana(c) || isHangulCharacter(c);
/// ```
fn is_cjk_character(character: char) -> bool {
    return is_han(character)
        || is_hiragana(character)
        || is_katakana(character)
        || is_hangul_character(character);
}

/// What:
///      `fn is_mid_syllable_continuation(before: Option<char>, at: char) -> bool`.
///  Tests whether `at` is a vowel after a leading jamo or a trailing jamo after a vowel jamo.
/// Why:
///       NFKD takes a Hangul syllable apart into jamo,
///  and a match must not begin in the middle of that syllable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isMidSyllableContinuation = (before: string | undefined, at: string) =>
///   before !== undefined &&
///   ((isHangulVowelJamo(at) && isHangulLeadingJamo(before)) ||
///    (isHangulTrailingJamo(at) && isHangulVowelJamo(before)));
/// ```
fn is_mid_syllable_continuation(
    before: Option<char>,
    at: char,
) -> bool {
    let Some(before_character) = before else {
        return false;
    };
    if is_hangul_vowel_jamo(at) {
        return is_hangul_leading_jamo(before_character);
    }
    if is_hangul_trailing_jamo(at) {
        return is_hangul_vowel_jamo(before_character);
    }
    return false;
}

/// What:
///      `pub(crate) fn may_term_begin(earlier: Option<char>, before: Option<char>, at: char) -> bool`.
///  Tests whether a search term may begin at `at`,
///  given the character `before` it and the character `earlier` before that.
/// Why:
///       One rule decides every allowed start for the matcher,
///  the index keys and the tier search,
///  so the index and the oracle can never disagree.
///  A term begins at the start of a name,
///  after any word separator
///  (and an apostrophe separates unless a letter,
///      a digit or a mark stands right before it),
///  at a CJK character not in the middle of a Hangul syllable,
///  or at a letter or digit after a CJK character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mayTermBegin = (earlier: string | undefined, before: string | undefined, at: string): boolean => {
///   if (before === undefined || isWordSeparator(earlier, before)) return true;
///   if (isMidSyllableContinuation(before, at)) return false;
///   if (isCjkCharacter(at)) return true;
///   return isCjkCharacter(before) && /[\p{L}\p{N}]/u.test(at);
/// };
/// ```
pub(crate) fn may_term_begin(
    earlier: Option<char>,
    before: Option<char>,
    at: char,
) -> bool {
    let Some(before_character) = before else {
        return true;
    };
    if is_word_separator(earlier, before_character) {
        return true;
    }
    if is_mid_syllable_continuation(Some(before_character), at) {
        return false;
    }
    if is_cjk_character(at) {
        return true;
    }
    return is_cjk_character(before_character) && at.is_alphanumeric();
}

/// What:
///      `pub(crate) fn starts_inside_run(earlier: Option<char>, before: Option<char>, at: char) -> bool`.
///  Tests whether a match beginning at `at` starts inside a run of CJK characters.
/// Why:
///       D197 ranks a match inside such a run below a match at a word start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const startsInsideRun = (earlier: string | undefined, before: string | undefined, at: string) =>
///   before !== undefined && isCjkCharacter(before) && mayTermBegin(earlier, before, at);
/// ```
pub(crate) fn starts_inside_run(
    earlier: Option<char>,
    before: Option<char>,
    at: char,
) -> bool {
    let Some(before_character) = before else {
        return false;
    };
    if !is_cjk_character(before_character) {
        return false;
    }
    return may_term_begin(earlier, Some(before_character), at);
}
