//! The tests of the member pattern reader and its matcher:
//! each shape `glob` matches `?`,
//! a class or a `*` by,
//! each shape `glob` refuses,
//! and a pattern long enough to have aborted the release.

use super::ComponentPattern;

/// A pattern held open by a name it must not match,
/// and the answer the release gave for it:
/// a call of the matcher per byte of the pattern,
/// and a stack that grew with it
/// (Low 2 of the second-pass read of `0.1.5-alpha.25`).
///
/// The number is the shortest pattern the read measured the release aborting the whole process on,
/// 250,000 stars,
/// which is 250,000 bytes and inside the manifest's 1 MiB bound.
const LONGEST_PATTERN_THE_RELEASE_ABORTED_ON: usize = 250_000;

/// A name the file system allows at most:
/// 255 bytes,
/// which is `NAME_MAX` of the folder these tests are built in.
const LONGEST_NAME: usize = 255;

/// The runs of one legal pattern this control matches against the longest name:
/// 20,000 `*a` pairs,
/// which is inside the manifest's 1 MiB bound (40,001 bytes) and walks 20,000 tokens over at most 255 characters.
///
/// The number is sized by hand from that bound:
/// a pattern of 250,000 such runs would cost 255 times 250,000 steps,
/// which is one second of a debug build,
/// and the shape the read measured the release failing on is the refusal above rather than a pattern this size.
const RUNS_IN_THE_LONGEST_LEGAL_PATTERN: usize = 20_000;

#[test]
fn the_matcher_reads_the_glob_language_its_controls_do() {
    // What: the shapes of the pattern language the release read differently from the `glob` crate cargo expands with.
    // Why: `?` was matched against one byte, `[...]` was taken as a literal name and `[!...]` as one too, so a member cargo builds
    // in was not read and the nightly its pin names was retired (Medium 1 of the second-pass read of `0.1.5-alpha.25`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(match('m', 'm')).toBe(true); expect(match('a', '[ab]')).toBe(true); expect(match('é', '?')).toBe(true);
    // ```
    let literal: ComponentPattern = ComponentPattern::parse("m").expect("a literal name");
    assert!(
        literal.matches("m"),
        "a literal component names its own folder"
    );
    assert!(
        !literal.matches("mm"),
        "a literal component names no other folder"
    );
    // What: `[ab]` is a character class, and `a` is one of its characters.
    // Why: the release took the whole text as a folder name and read nothing in `crates/a`.
    //
    // In TS you'd write (pseudocode):
    // // expect(match('a', '[ab]')).toBe(true)
    let class: ComponentPattern = ComponentPattern::parse("[ab]").expect("a class");
    assert!(
        class.matches("a"),
        "a class matches the characters it lists"
    );
    assert!(
        class.matches("b"),
        "a class matches every character it lists"
    );
    assert!(
        !class.matches("c"),
        "a class matches no character it does not list"
    );
    assert!(
        !class.matches("ab"),
        "a class is one character and not a run of them"
    );
    let negated: ComponentPattern = ComponentPattern::parse("[!ab]").expect("a negated class");
    assert!(
        negated.matches("c"),
        "a negated class matches a character it does not list"
    );
    assert!(
        !negated.matches("a"),
        "a negated class matches no character it lists"
    );
    let ranged: ComponentPattern = ComponentPattern::parse("[a-c]x").expect("a class with a range");
    assert!(
        ranged.matches("bx"),
        "a range matches every character between its ends"
    );
    assert!(
        !ranged.matches("dx"),
        "a range matches nothing past its last character"
    );
    // What: `?` is one character, so a name of one two-byte character matches it.
    // Why: the release compared bytes, so `crates/?` named no folder called `crates/é` and the pin inside it was not read.
    //
    // In TS you'd write (pseudocode):
    // // expect(match('é', '?')).toBe(true)
    let one_character: ComponentPattern = ComponentPattern::parse("?").expect("one character");
    assert!(
        one_character.matches("é"),
        "one character of two bytes is one character"
    );
    assert!(
        !one_character.matches("éé"),
        "one character is not two of them"
    );
    let star: ComponentPattern = ComponentPattern::parse("crates*").expect("a run");
    assert!(star.matches("crates"), "a run matches no character at all");
    assert!(
        star.matches("crates-two"),
        "a run matches any run of characters"
    );
    let middle: ComponentPattern = ComponentPattern::parse("a*b*c").expect("two runs");
    assert!(middle.matches("abc"), "each run may match no character");
    assert!(
        middle.matches("axxbyyc"),
        "each run matches the characters between the literals"
    );
    assert!(
        !middle.matches("axxbyy"),
        "the last literal is matched at the end and nowhere else"
    );
    let any: ComponentPattern = ComponentPattern::parse("*").expect("one run alone");
    assert!(any.matches(""), "one run alone matches an empty name");
    assert!(any.matches("anything"), "one run alone matches any name");
    let mixed: ComponentPattern =
        ComponentPattern::parse("*[0-9]?").expect("a run, a class and one character");
    assert!(
        mixed.matches("a7é"),
        "the class and the character are read after the run"
    );
    assert!(
        !mixed.matches("aé"),
        "the class needs one character of its own"
    );
}

#[test]
fn a_pattern_cargo_refuses_is_refused_rather_than_matched() {
    // What: the four shapes the `glob` crate refuses, and the reason each refusal gives.
    // Why: a manifest cargo refuses is one no build ever used, so the pass names the manifest and keeps every dated nightly instead
    // of driving the matcher into a pattern the release could not end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(refused('***')).toContain('in a row'); expect(refused('a**b')).toContain('whole path component'); expect(refused('[ab')).toContain('no character class');
    // ```
    for pattern in ["***", "a***b"] {
        let why: String =
            ComponentPattern::parse(pattern).expect_err("a run of three stars is refused");
        assert!(why.contains("in a row"), "{pattern}: {why}");
        assert!(
            why.contains(pattern),
            "the refusal names the pattern: {why}"
        );
    }
    for pattern in ["a**b", "**b", "a**"] {
        let why: String =
            ComponentPattern::parse(pattern).expect_err("a `**` that is no component is refused");
        assert!(why.contains("whole path component"), "{pattern}: {why}");
    }
    for pattern in ["[ab", "[!ab", "["] {
        let why: String = ComponentPattern::parse(pattern)
            .expect_err("a class with no closing bracket is refused");
        assert!(why.contains("no character class"), "{pattern}: {why}");
    }
    // The controls: the two stars that are a whole component are read by the caller as a walk, and one pair inside a class' text is
    // no refusal, because a `*` inside `[...]` is a character of the class like any other.
    assert!(
        ComponentPattern::parse("[*]").is_ok(),
        "a `*` inside a class is one of its characters"
    );
    assert!(
        ComponentPattern::parse("a*b").is_ok(),
        "one run between literals is read"
    );
}

#[test]
fn a_pattern_the_release_aborted_on_is_refused_before_it_is_matched() {
    // What: one component of `LONGEST_PATTERN_THE_RELEASE_ABORTED_ON` stars before one letter, which is the shape the read ran against the
    // release: a run of stars and then a name that cannot match it.
    // Why: `***` in a row is not a pattern cargo's glob reads, so no cargo build accepted such a manifest, and the release drove its
    // recursive matcher into it and aborted the whole process before any mechanism ran
    // (Low 2 of the second-pass read of `0.1.5-alpha.25`). The pass now names the manifest and keeps every dated nightly instead, and
    // the answer comes back at once: reading the component is one pass over its characters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refused = ComponentPattern.parse('*'.repeat(250_000) + 'b'); expect(refused.error).toContain('in a row')
    // ```
    let pattern: String = format!("{}b", "*".repeat(LONGEST_PATTERN_THE_RELEASE_ABORTED_ON));
    let why: String = ComponentPattern::parse(&pattern)
        .expect_err("a run of 250,000 stars is a pattern cargo refuses and this reader refuses it rather than matching it");
    assert!(why.contains("in a row"), "{why}");
}

#[test]
fn a_pattern_of_many_legal_runs_neither_recurses_nor_hangs() {
    // What: a pattern of `RUNS_IN_THE_LONGEST_LEGAL_PATTERN` runs, each a `*` and a letter, matched against a name as long as the file
    // system allows.
    // Why: a run of stars is one token, so the token list is what the matcher walks, and the bound in `matches`' documentation is
    // (name characters + 1) times (tokens + 1) steps. The release called its matcher once per byte and could not end on a pattern
    // cargo accepts either, which is the half of Low 2 that a refusal alone does not answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pattern = '*a'.repeat(20_000) + 'b'; expect(ComponentPattern.parse(pattern).matches('a'.repeat(255))).toBe(false)
    // ```
    let pattern: String = format!("{}b", "*a".repeat(RUNS_IN_THE_LONGEST_LEGAL_PATTERN));
    let compiled: ComponentPattern = ComponentPattern::parse(&pattern)
        .expect("many runs of one star, each followed by a letter");
    let name: String = "a".repeat(LONGEST_NAME);
    assert!(
        !compiled.matches(&name),
        "a name that has no room for the tokens left is not matched, and the answer comes back"
    );
    // What: the control, the same shape against a name that spells what the pattern asks for and ends in its last letter.
    // Why: the two assertions are not both a refusal, so the matcher really is walking the runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(ComponentPattern.parse('*a'.repeat(200) + 'b').matches('a'.repeat(200) + 'b')).toBe(true)
    // ```
    let shorter: String = format!("{}b", "*a".repeat(200));
    let shorter_pattern: ComponentPattern =
        ComponentPattern::parse(&shorter).expect("two hundred runs of one star");
    assert!(
        shorter_pattern.matches(&format!("{}b", "a".repeat(200))),
        "a name that spells the runs' letters and the last letter is matched"
    );
}
