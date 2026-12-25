//! Tests of the fonts of the first window against every system font of this machine.
//! They compare glyph lookups,
//! and need fontconfig and fonts but no screen.

/// Everything of the file under test.
/// What:
///     `super::*` imports every name of the module this file belongs to,
/// its private ones included.
/// Why:
///     The tests look at its parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fonts from './fonts_of_picker_windows.ts';
/// ```
use super::*;
/// A one-way pipe between threads.
/// What:
///     `mpsc::channel` answers a sending and a receiving end.
/// Why:
///     A test holds a loading thread unfinished until it lets it go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { promise, resolve } = Promise.withResolvers<void>();
/// ```
use std::sync::mpsc;

/// What:
///     One writing system:
///     its name for a failure's text,
///     its four-letter script name,
///     and a text in it.
///     `&'static str` is text written into the program,
///     which lasts as long as the program does.
/// Why:
///     Each script a link,
///     a row or a message can be written in is looked at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Sample = [name: string, script: string, text: string];
/// ```
type Sample = (&'static str, &'static [u8; 4], &'static str);

/// What:
///     The samples.
///     `&[Sample]` is a borrowed list of them.
/// Why:
///     Latin with accents,
///     the scripts the brief of this change names (Chinese,
///     Japanese,
///     Korean,
///     Arabic,
///     Devanagari,
///     emoji) and a few more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SAMPLES: readonly Sample[];
/// ```
const SAMPLES: &[Sample] = &[
    ("Latin", b"Latn", "https://example.test/Ärger-čeština-Tiếng-Việt?q=a%20b"),
    ("Greek", b"Grek", "https://example.test/Καλημέρα"),
    ("Cyrillic", b"Cyrl", "https://example.test/Привет"),
    ("Chinese", b"Hani", "https://example.test/中文网页"),
    ("Japanese", b"Hira", "https://example.test/こんにちはカタカナ"),
    ("Korean", b"Hang", "https://example.test/안녕하세요"),
    ("Arabic", b"Arab", "https://example.test/مرحبا"),
    ("Hebrew", b"Hebr", "https://example.test/שלום"),
    ("Devanagari", b"Deva", "https://example.test/नमस्ते"),
    ("Thai", b"Thai", "https://example.test/สวัสดี"),
    ("emoji", b"Zsye", "https://example.test/😀🚀"),
];

/// The first character of the blocks emoji stand in,
/// which the text library also looks up among emoji fonts.
const FIRST_EMOJI: char = '\u{1F000}';

/// What:
///     The font a text library with every system font draws `c` from,
///     or nothing when no font has it.
/// Why:
///     This is the choice Slint's text library makes for one character:
///     the families of the interface font's
///     role and of sans-serif,
///     the emoji family for an emoji,
///     then the fallback fonts of the script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function faceEveryFontDraws(every: EveryFont, c: string, script: string): Face | undefined
/// ```
fn face_every_font_draws(
    every: &mut EveryFont,
    c: char,
    script: &[u8; 4],
) -> Option<fontique::QueryFont> {
    let mut query = every.collection.query(&mut every.source_cache);
    // What:     `Vec<fontique::QueryFamily>` is a list of family names to ask; `.extend` and `.push` add to it.
    // Why:      An emoji is also looked for among the emoji fonts, after the others.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const families = [...FAMILIES_SLINT_ASKS, ...(isEmoji ? ['emoji'] : [])];
    // ```
    let mut families: Vec<fontique::QueryFamily> = Vec::new();
    families.extend(FAMILIES_SLINT_ASKS.map(fontique::QueryFamily::Generic));
    if c >= FIRST_EMOJI {
        families.push(fontique::QueryFamily::Generic(fontique::GenericFamily::Emoji));
    }
    query.set_families(families);
    query.set_fallbacks(fontique::FallbackKey::new(fontique::Script::from_bytes(*script), None));
    // What:     `.matches_with(|font| ...)` offers the fonts in order until the closure answers `Stop`.
    //           `Some(font.clone())` keeps a copy of the chosen one.
    // Why:      The first font with a glyph is the one drawn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return query.find((font) => font.glyphOf(c) !== 0);
    // ```
    let mut chosen: Option<fontique::QueryFont> = None;
    query.matches_with(|font| {
        if glyph_of(font, c).is_some() {
            chosen = Some(font.clone());
            return fontique::QueryStatus::Stop;
        }
        return fontique::QueryStatus::Continue;
    });
    return chosen;
}

/// The glyph a font draws for a character,
/// or nothing when it has none.
fn glyph_of(
    font: &fontique::QueryFont,
    c: char,
) -> Option<u32> {
    // `?` returns nothing at once; `.filter` turns glyph 0, the box, into nothing.
    return font.charmap()?.map(c).filter(|glyph| return *glyph != 0);
}

/// What:
///     Whether two choices are the same font drawn the same way:
///     the same file contents,
///     the same face in it
///     and the same adjustments.
/// Why:
///     Two equal choices draw equal pixels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sameFace(one: Face, other: Face): boolean
/// ```
fn same_face(
    one: &fontique::QueryFont,
    other: &fontique::QueryFont,
) -> bool {
    return one.blob.data() == other.blob.data()
        && one.index == other.index
        && one.synthesis == other.synthesis;
}

/// What:
///     `#[test]` marks the function as a test.
///     The interface font's face for each weight is compared with the one every system font would choose.
/// Why:
///     The first window has to use the font the desktop would give it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the interface font alone chooses the same faces', () => { });
/// ```
#[test]
fn the_interface_font_alone_chooses_the_faces_every_system_font_would() {
    // `.expect(text)` ends the test with the text when there is nothing.
    let (_, faces) = interface_font_alone().expect("this machine has an interface font");
    let mut every = load_every_font();
    // `.zip` walks two lists side by side.
    for (weight, face) in TEXT_WEIGHTS.iter().zip(&faces) {
        let chosen = face_for_weight(&mut every.collection, &mut every.source_cache, *weight)
            .expect("a font for the weight");
        let name = every.collection.family_name(chosen.family.0).map(str::to_owned);
        // `assert!` ends the test with the message when the condition does not hold.
        assert!(
            same_face(face, &chosen),
            "weight {weight}: every system font would choose another face, of the family {name:?}"
        );
    }
}

/// What:
///     For each sample:
///     a text the check says the interface font draws is drawn from the same font,
///     with the
///     same glyphs,
///     by a full load;
///     every other text makes the program load every system font.
///     A script no font of this machine has is named on standard error.
/// Why:
///     No character may be missing or be a box when a system font has it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('every character is drawn as a full load draws it', () => { });
/// ```
#[test]
fn every_character_is_drawn_as_every_system_font_would_draw_it() {
    let (_, faces) = interface_font_alone().expect("this machine has an interface font");
    let mut every = load_every_font();
    // `Vec::new()` is an empty list of the scripts no font here has.
    let mut without_a_font: Vec<&str> = Vec::new();
    for (name, script, text) in SAMPLES {
        // `.chars()` walks the characters.
        let missing = text
            .chars()
            .find(|c| return face_every_font_draws(&mut every, *c, script).is_none());
        if let Some(c) = missing {
            eprintln!(
                "NOT CHECKED: no font on this machine has the {name} character U+{:04X}; it is a box with or without this change",
                u32::from(c)
            );
            without_a_font.push(name);
            continue;
        }
        if !draws_every_character(&faces, &[*text]) {
            eprintln!("{name}: the interface font lacks a character; every system font is loaded before the window");
            continue;
        }
        eprintln!("{name}: the interface font draws every character");
        for c in text.chars() {
            let chosen = face_every_font_draws(&mut every, c, script).expect("a font has every character of this text");
            assert!(
                same_face(&faces[0], &chosen) && glyph_of(&faces[0], c) == glyph_of(&chosen, c),
                "{name}: every system font draws U+{:04X} from another font than the interface font",
                u32::from(c)
            );
        }
    }
    eprintln!("scripts without a font here: {without_a_font:?}");
}

/// What:
///     A state as the program holds it after its start,
///     with a loading thread that stays unfinished until
///     the returned sender is used or dropped.
///     `Sender<()>` sends an empty value.
/// Why:
///     The decision about waiting is watched without a clock:
///     an unfinished thread stays unfinished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startHeld(): () => void
/// ```
fn start_with_a_held_loading_thread() -> mpsc::Sender<()> {
    let (_, faces) = interface_font_alone().expect("this machine has an interface font");
    let (release, released) = mpsc::channel::<()>();
    // What:     `move || { ... }` is an arrow function that takes over the values it names; `.recv()` waits
    //           until something is sent or the sending end is gone.
    // Why:      The thread stands for a load that has not finished.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const loading = released.then(loadEveryFont);
    // ```
    let loading = std::thread::spawn(move || {
        // `.ok()` turns the answer into "a value or nothing", which is left unused.
        released.recv().ok();
        return load_every_font();
    });
    INTERFACE_FONT_ONLY.with_borrow_mut(|state| {
        *state = Some(InterfaceFontOnly {
            faces,
            loading: Some(loading),
        });
    });
    return release;
}

/// What:
///     A text the interface font draws waits for nothing,
///     in the first window and in a later one while the
///     load goes on;
///     a text with another script takes every font,
///     and so does a later window once loaded.
/// Why:
///     The first window must not wait for the system's fonts,
///     and no character may be missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('only a missing character waits', () => { });
/// ```
#[test]
fn only_a_missing_character_takes_every_system_font_before_it_is_loaded() {
    let release = start_with_a_held_loading_thread();
    let latin = ["https://example.test/page", "Firefox"];
    // `matches!(value, pattern)` is true when the value is that case.
    // The first window, then a later one while the load goes on.
    assert!(matches!(what_is_due(&latin, true), Due::Nothing));
    assert!(matches!(what_is_due(&latin, false), Due::Nothing));
    // What:     `let Due::EveryFont(only) = ... else { panic!(...) };` takes the state out of the case, or ends
    //           the test.
    // Why:      A missing character cannot wait for a later window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const due = whatIsDue(['中文'], false); expect(due.kind).toBe('every-font');
    // ```
    let Due::EveryFont(only) = what_is_due(&["https://example.test/中文"], false) else {
        panic!("a Chinese link did not ask for every system font");
    };
    assert!(matches!(what_is_due(&latin, false), Due::Nothing));
    release.send(()).expect("let the loading thread go");
    only.loading
        .expect("a loading thread")
        .join()
        .expect("the loading thread finished");
}

/// A later window takes every system font once they are loaded;
/// the first window never does for a text
/// the interface font draws.
#[test]
fn a_later_window_takes_the_loaded_fonts_and_the_first_one_does_not() {
    let release = start_with_a_held_loading_thread();
    release.send(()).expect("let the loading thread go");
    // What:     `while !finished` asks again until the thread is done; `std::thread::yield_now` lets others run.
    // Why:      The test needs a finished load before the first window, with no time limit of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await loading;
    // ```
    while !INTERFACE_FONT_ONLY.with_borrow(|state| {
        return state
            .as_ref()
            .and_then(|only| return only.loading.as_ref())
            .is_some_and(JoinHandle::is_finished);
    }) {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(matches!(what_is_due(&["Firefox"], true), Due::Nothing));
    assert!(matches!(what_is_due(&["Firefox"], false), Due::EveryFont(_)));
    assert!(matches!(what_is_due(&["Firefox"], false), Due::Nothing));
}
