//! The fonts the picker's windows draw with,
//! so that the first window of a process does not wait for every font of the system.
//!
//! Loading every system font is what Slint does by itself,
//! on a thread it starts and then waits for.
//! Here Slint is handed the desktop's interface font alone before it starts,
//! and every system font is loaded on a thread of this file's own,
//! which nothing waits for
//! until a text holds a character the interface font does not have.
//!
//! A window drawn with the interface font alone looks as it did:
//! each of its characters would have been drawn from that font anyway.

/// The interface font,
/// from this crate.
/// What:
///     `crate::` starts a path at this crate's own top.
/// The module `interface_font` asks the operating system which files that font is.
/// Why:
///     Slint is handed those files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as interfaceFont from './interface_font_through_fontconfig_on_linux.ts';
/// ```
use crate::interface_font;
/// A program's own lines.
/// What:
///     `write_line` writes to standard error and never ends the program over it.
///     `browser_selector_shared_by_client_and_server::` is the library the server and its client share.
/// Why:
///     The lines say which fonts a window had,
///     which the tests read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeLine } from '@monochromatic-dev/browser-selector-shared-by-client-and-server/lines';
/// ```
use browser_selector_shared_by_client_and_server::lines_written_to_standard_error::write_line;

/// The font library under Slint.
/// What:
///     `fontique` is the font library of the Linebender group:
/// it keeps a collection of fonts and picks one for a text.
/// Slint re-exports the version it uses behind its `unstable-fontique-012` feature,
///     and the name says the library's version,
/// 0.12.
/// Why:
///     Slint takes its fonts as a `fontique` collection,
/// and only that version's type fits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fontique from 'fontkit';
/// ```
use slint::fontique_012::fontique;

/// A value of one thread that is copied in and out.
/// What:
///     `Cell` holds a small value that is replaced as a whole.
/// Why:
///     One true-or-false value of the thread changes once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a module-level `let`.
/// ```
use std::cell::Cell;
/// A value of one thread that may change.
/// What:
///     `RefCell` holds a value and lets one borrow at a time change it,
/// checked while the program runs.
///     Its siblings are `Cell` (copied in and out) and `Mutex` (shared between threads).
/// Why:
///     Only the thread that owns the windows reaches this state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a module-level `let`.
/// ```
use std::cell::RefCell;
/// A handle on a started thread.
/// What:
///     `JoinHandle<T>` is what starting a thread answers;
/// `join` waits for it and takes its result `T`.
/// Why:
///     The loaded fonts come back through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `Promise<T>`.
/// ```
use std::thread::JoinHandle;

/// What:
///     The weights the markup draws text in:
///     400,
///     and 600 for the selected row.
///     `[f32; 2]` is a list of exactly two numbers;
///     `f32` is a 32-bit fraction (not `f64`),
///     which is the font library's type for a weight.
/// Why:
///     A family can keep each weight in its own file,
///     with its own characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEXT_WEIGHTS = [400, 600] as const;
/// ```
const TEXT_WEIGHTS: [f32; 2] = [400.0, 600.0];

/// What:
///     The family lists Slint asks,
///     in its order,
///     for a text whose markup names no family.
///     `GenericFamily` names a role such as "the system's interface font",
///     not one font.
/// Why:
///     The interface font has to be first in both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FAMILIES_SLINT_ASKS = ['system-ui', 'sans-serif'] as const;
/// ```
const FAMILIES_SLINT_ASKS: [fontique::GenericFamily; 2] = [
    fontique::GenericFamily::SystemUi,
    fontique::GenericFamily::SansSerif,
];

/// What:
///     The writing systems whose fallback fonts are looked up ahead:
///     Latin,
///     and Han,
///     which the text library asks for with every script.
///     A script's name is four bytes;
///     `&[u8; 4]` is a borrowed list of exactly four.
/// Why:
///     The first window of a process looks them up;
///     a later window then finds them looked up,
///     as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCRIPTS_LOOKED_UP_AHEAD = ['Latn', 'Hani'] as const;
/// ```
const SCRIPTS_LOOKED_UP_AHEAD: [&[u8; 4]; 2] = [b"Latn", b"Hani"];

/// The character a text too long for its line ends in.
const ELLIPSIS: char = '\u{2026}';

/// What:
///     The variables with which Slint is told fonts of the user's own choosing.
/// Why:
///     With one set,
///     Slint's own way of loading is left as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FONT_VARIABLES = ['SLINT_DEFAULT_FONT', 'SLINT_FONT_PATH'] as const;
/// ```
const FONT_VARIABLES: [&str; 2] = ["SLINT_DEFAULT_FONT", "SLINT_FONT_PATH"];

/// What:
///     Every system font,
///     as Slint would have loaded it.
///     `struct` declares a record type with owned fields.
/// Why:
///     The thread that loads them hands both parts over together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EveryFont = { collection: fontique.Collection; sourceCache: fontique.SourceCache };
/// ```
struct EveryFont {
    /// The fonts and families.
    collection: fontique::Collection,
    /// The font files read so far.
    source_cache: fontique::SourceCache,
}

/// What:
///     The state while Slint holds the interface font alone.
/// Why:
///     A window's texts are checked against these faces until every system font is in place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InterfaceFontOnly = { faces: Face[]; loading?: Promise<EveryFont> };
/// ```
struct InterfaceFontOnly {
    /// The interface font's face for each weight of `TEXT_WEIGHTS`.
    /// What:
    ///     `Vec<fontique::QueryFont>` is an owned list;
    /// a `QueryFont` is a chosen font file with its data.
    faces: Vec<fontique::QueryFont>,
    /// The thread loading every system font;
    /// nothing when it could not be started.
    /// What:
    ///     `Option<JoinHandle<EveryFont>>` is "a thread's handle or nothing".
    loading: Option<JoinHandle<EveryFont>>,
}

// What:     `thread_local!` declares a variable of which every thread has its own; the `!` marks a macro, code
//           that writes code. Its type is a `RefCell` holding "a state or nothing"; nothing means Slint
//           loads fonts the way it does by itself.
// Why:      Slint's fonts belong to the thread that owns the windows.
//
// In TS you'd write (pseudocode):
// ```ts
// let interfaceFontOnly: InterfaceFontOnly | undefined;
// ```
thread_local! {
    /// The state of this thread's fonts.
    static INTERFACE_FONT_ONLY: RefCell<Option<InterfaceFontOnly>> = const { RefCell::new(None) };
    /// True until the first window of this thread was made ready.
    /// What:
    ///     `Cell<bool>` is a true-or-false value that is copied in and out,
    /// the sibling of `RefCell`.
    static BEFORE_THE_FIRST_WINDOW: Cell<bool> = const { Cell::new(true) };
}

/// What:
///     A value to keep for as long as the program shows windows.
///     Dropping it waits for the thread that loads every system font,
///     when one still runs.
///     `#[must_use]` makes the compiler complain when the value is thrown away at once.
/// Why:
///     A program that ends while another thread is inside a C library can crash on its way out,
///     and a program ends by more than one way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// using loading = startWithTheInterfaceFont(); // disposed when the block is left
/// ```
#[must_use]
pub struct LoadingOfEveryFont;

/// What:
///     `impl Drop` names what happens when the value goes out of use:
///     Rust calls `drop` then,
///     by itself.
///     `&mut self` is `this`,
///     lent to change.
/// Why:
///     Every way out of the function that keeps the value passes here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// loading[Symbol.dispose] = () => finishLoading();
/// ```
impl Drop for LoadingOfEveryFont {
    /// Waits for the loading thread,
    /// when one still runs.
    fn drop(&mut self) {
        finish_loading();
    }
}

/// What:
///     Hands Slint the desktop's interface font alone and starts loading every system font beside it.
///     Has to be called before anything starts Slint's platform.
///     `pub` offers it to the programs.
/// Why:
///     Slint then does not wait for the system's fonts when it starts.
///     When the interface font cannot be taken on its own,
///     nothing changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function startWithTheInterfaceFont(): Disposable
/// ```
pub fn start_with_the_interface_font() -> LoadingOfEveryFont {
    // What:     `.iter()` walks the names; `.any(|name| ...)` is true when one passes, with `|name| ...` an
    //           arrow function. `std::env::var_os` reads a variable as "a value or nothing".
    // Why:      Fonts of the user's choosing are Slint's to load.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (FONT_VARIABLES.some((name) => process.env[name] !== undefined)) return;
    // ```
    if FONT_VARIABLES
        .iter()
        .any(|name| return std::env::var_os(name).is_some())
    {
        return LoadingOfEveryFont;
    }
    // What:     `let Some(faces) = ... else { ... };` takes the value out of the `Option`, or runs the block,
    //           which leaves the function.
    // Why:      Without the interface font the picker starts as it did before.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const faces = supplyTheInterfaceFont(); if (faces === undefined) return;
    // ```
    let Some(faces) = supply_the_interface_font() else {
        write_line("picker: the interface font cannot be used on its own; every system font is loaded first");
        return LoadingOfEveryFont;
    };
    // What:     `std::thread::Builder::new().name(...).spawn(|| { ... })` starts a named thread that runs the
    //           arrow function (`|| ...` has no parameters); `.ok()` turns a failure to start into nothing.
    // Why:      The fonts load beside the start of the window system, as Slint's own thread did.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const loading = loadEveryFont(); // not awaited
    // ```
    let loading = std::thread::Builder::new()
        .name("every-system-font".into())
        .spawn(|| {
            let every = load_every_font();
            write_line("picker: every system font is loaded");
            return every;
        })
        .ok();
    // `.with_borrow_mut(|state| ...)` lends this thread's value to be changed; `*state = ...` writes into it.
    INTERFACE_FONT_ONLY.with_borrow_mut(|state| {
        *state = Some(InterfaceFontOnly { faces, loading });
    });
    return LoadingOfEveryFont;
}

/// What:
///     Gives Slint a collection holding the interface font alone,
///     and answers that font's faces,
///     or nothing when any step is refused.
/// Why:
///     The faces are what later texts are checked against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function supplyTheInterfaceFont(): Face[] | undefined
/// ```
fn supply_the_interface_font() -> Option<Vec<fontique::QueryFont>> {
    // `?` returns nothing at once when there is no such collection; the pair is taken apart.
    let (collection, faces) = interface_font_alone()?;
    // What:     `set_shared_collection` hands Slint the collection; `.ok()?` returns nothing when Slint has
    //           started already and refuses it.
    // Why:      This is what keeps Slint from loading the system's fonts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // slint.setSharedCollection(collection);
    // ```
    slint::fontique_012::set_shared_collection(collection).ok()?;
    // `Some(faces)` is "there is a value".
    return Some(faces);
}

/// What:
///     A collection that holds the desktop's interface font and no other,
///     and that font's face for each weight of the markup;
///     nothing when any step is refused.
///     `(A, B)` is a pair,
///     as TS's `[A, B]`.
/// Why:
///     Kept apart from handing it to Slint,
///     so that a test can compare it with every system font.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function interfaceFontAlone(): [fontique.Collection, Face[]] | undefined
/// ```
fn interface_font_alone() -> Option<(fontique::Collection, Vec<fontique::QueryFont>)> {
    // `?` returns nothing at once when the operating system names no interface font.
    let font = interface_font::of_this_desktop()?;
    // What:     A collection that shares its data between its copies, without the system's fonts.
    // Why:      Slint keeps copies of it, and loading the system's fonts is what is avoided.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const collection = new fontique.Collection({ shared: true, systemFonts: false });
    // ```
    let mut collection = fontique::Collection::new(fontique::CollectionOptions {
        shared: true,
        system_fonts: false,
    });
    // `&font.files` lends the paths; each file is read and its faces are added.
    collection.load_fonts_from_paths(&font.files);
    // `.family_id(&name)` answers the family's number in this collection, or nothing when no face has the name.
    let family = collection.family_id(&font.family)?;
    // What:     `for generic in ...` walks the two roles; `std::iter::once(family)` is a list of that one.
    // Why:      A text without a family name is drawn from these lists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const generic of FAMILIES_SLINT_ASKS) collection.setGenericFamilies(generic, [family]);
    // ```
    for generic in FAMILIES_SLINT_ASKS {
        collection.set_generic_families(generic, std::iter::once(family));
    }
    // `SourceCache::default()` is an empty store of read font files, for choosing each weight's face.
    let mut source_cache = fontique::SourceCache::default();
    let mut faces: Vec<fontique::QueryFont> = Vec::new();
    for weight in TEXT_WEIGHTS {
        // `&mut` lends each to be changed; `.push` appends.
        faces.push(face_for_weight(&mut collection, &mut source_cache, weight)?);
    }
    return Some((collection, faces));
}

/// What:
///     The font the text library chooses first for a text in this weight,
///     or nothing.
///     `&mut` lends a value to be changed.
/// Why:
///     Asked the way Slint asks,
///     so that the answer is what a window draws with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function faceForWeight(collection: fontique.Collection, cache: fontique.SourceCache, weight: number): Face | undefined
/// ```
fn face_for_weight(
    collection: &mut fontique::Collection,
    source_cache: &mut fontique::SourceCache,
    weight: f32,
) -> Option<fontique::QueryFont> {
    // `.query(...)` starts a question to the collection.
    let mut query = collection.query(source_cache);
    // `.map(QueryFamily::Generic)` turns each role into the form the question takes.
    query.set_families(FAMILIES_SLINT_ASKS.map(fontique::QueryFamily::Generic));
    // `..Default::default()` fills the other fields with their usual values: upright, of normal width.
    query.set_attributes(fontique::Attributes {
        weight: fontique::FontWeight::new(weight),
        ..Default::default()
    });
    return query.first_available_font();
}

/// What:
///     Loads every system font the way Slint does,
///     and looks up what a first window would have looked up.
/// Why:
///     It runs on a thread of its own,
///     and the windows made after it are as fast as they were.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loadEveryFont(): EveryFont
/// ```
fn load_every_font() -> EveryFont {
    // What:     The same collection Slint's own thread makes: every system font, shared between its copies.
    // Why:      Later windows have to find the fonts they found before.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const collection = new fontique.Collection({ shared: true, systemFonts: true });
    // ```
    let mut collection = fontique::Collection::new(fontique::CollectionOptions {
        shared: true,
        system_fonts: true,
    });
    // `SourceCache::new_shared()` is a store of read font files that its copies share, as Slint's is.
    let mut source_cache = fontique::SourceCache::new_shared();
    for weight in TEXT_WEIGHTS {
        // `drop(...)` throws the answer away: the collection keeps what it looked up.
        drop(face_for_weight(&mut collection, &mut source_cache, weight));
    }
    for script in SCRIPTS_LOOKED_UP_AHEAD {
        // `Script::from_bytes(*script)` reads the four bytes as a script's name; `*` follows the reference.
        let key = fontique::FallbackKey::new(fontique::Script::from_bytes(*script), None);
        // `.count()` walks the answer; what matters is that the collection remembers the fallback family.
        collection.fallback_families(key).count();
    }
    // `EveryFont { ... }` is the record; it is the function's answer.
    return EveryFont {
        collection,
        source_cache,
    };
}

/// What:
///     Whether every character of `texts` has a glyph in each of `faces`.
///     `&[&str]` lends a list of borrowed texts.
/// Why:
///     A character without one would be drawn as a box,
///     or not at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function drawsEveryCharacter(faces: Face[], texts: readonly string[]): boolean
/// ```
fn draws_every_character(
    faces: &[fontique::QueryFont],
    texts: &[&str],
) -> bool {
    // What:     `.all(|face| ...)` is true when every face passes. `let Some(charmap) = ... else` takes the
    //           font's table from characters to glyphs, or answers no.
    // Why:      A font whose table cannot be read is not known to draw anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return faces.every((face) => [...texts.join(''), '…'].every((c) => isControl(c) || face.glyphOf(c)));
    // ```
    return faces.iter().all(|face| {
        let Some(charmap) = face.charmap() else {
            return false;
        };
        // What:     `.iter().copied().flat_map(str::chars)` walks every character of every text: `copied` hands
        //           each borrowed text on, and `str::chars` names the function applied to it.
        //           `.chain(...)` adds the ellipsis; `.filter(...)` leaves out control characters such as a
        //           line break, which draw nothing; `.map(c)` answers the glyph's number, where 0 is the box
        //           a font draws for a character it does not have. `u32::from(c)` is the character's number.
        // Why:      One character without a glyph is enough.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return characters.every((c) => (charmap.get(c) ?? 0) !== 0);
        // ```
        return texts
            .iter()
            .copied()
            .flat_map(str::chars)
            .chain(std::iter::once(ELLIPSIS))
            .filter(|c| return !c.is_control())
            .all(|c| return charmap.map(u32::from(c)).is_some_and(|glyph| return glyph != 0));
    });
}

/// What:
///     What the texts about to be shown ask of the fonts.
///     `enum` declares a value that is one of these cases.
/// Why:
///     The decision is made apart from acting on it,
///     so that a test can watch it without a window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Due = { kind: 'nothing' } | { kind: 'every-font'; state: InterfaceFontOnly };
/// ```
enum Due {
    /// Slint's fonts draw the texts as they are.
    Nothing,
    /// Every system font has to be put in place now;
    /// the state comes out with the case.
    EveryFont(
        /// What Slint holds until then.
        InterfaceFontOnly,
    ),
}

/// What:
///     Decides what `texts` ask of the fonts,
///     and takes the state out when every font is due.
///     `first` says whether they are the first window's.
///     Nothing here waits.
/// Why:
///     A first window whose texts the interface font draws waits for nothing;
///     a later window takes the system's fonts once they are there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatIsDue(texts: readonly string[], first: boolean): Due
/// ```
fn what_is_due(
    texts: &[&str],
    first: bool,
) -> Due {
    // `.with_borrow_mut(|state| ...)` lends this thread's value to be changed, for the length of the closure.
    return INTERFACE_FONT_ONLY.with_borrow_mut(|state| {
        // What:     `let Some(only) = state.as_ref() else { ... };` borrows the state, or leaves when there is none.
        // Why:      Without one, Slint loads fonts by itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (state === undefined) return { kind: 'nothing' };
        // ```
        let Some(only) = state.as_ref() else {
            return Due::Nothing;
        };
        // What:     `.is_some_and(JoinHandle::is_finished)` asks a started thread whether it is done, without
        //           waiting.
        // Why:      A missing character cannot wait for a later window; fonts that are there are taken.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const loaded = !first && settled(state.loading);
        // ```
        let loaded = !first && only.loading.as_ref().is_some_and(JoinHandle::is_finished);
        if loaded || !draws_every_character(&only.faces, texts) {
            // `.take()` empties the `Option` and answers what it held; `.map_or` is "the case, or nothing to do".
            return state.take().map_or(Due::Nothing, Due::EveryFont);
        }
        return Due::Nothing;
    });
}

/// What:
///     Makes sure Slint's fonts can draw `texts`,
///     before a window is made to show them or is given one.
///     Waits for every system font only when the interface font lacks a character of them.
/// Why:
///     No character of a link,
///     a row or a message may be missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function makeReadyToDraw(texts: readonly string[]): Promise<void>
/// ```
pub fn make_ready_to_draw(texts: &[&str]) {
    // What:     `.get()` copies the value out of the `Cell`.
    // Why:      The first window waits for nothing it does not need.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = beforeTheFirstWindow;
    // ```
    let first = BEFORE_THE_FIRST_WINDOW.get();
    // What:     `if let Due::EveryFont(only) = ...` runs the block when the answer is that case, taking the state
    //           out of it.
    // Why:      The other case has nothing to do.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (due.kind === 'every-font') await putEveryFontInPlace(due.state.loading);
    // ```
    if let Due::EveryFont(only) = what_is_due(texts, first) {
        put_every_font_in_place(only.loading);
    }
}

/// What:
///     Says,
///     once,
///     how many font families Slint held for the first window of this thread,
///     and counts every window after it as a later one.
///     Has to be called after a window was made,
///     when Slint's platform is there.
/// Why:
///     However the first window got its fonts,
///     the line shows it,
///     and the tests read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function noteThatAWindowWasMade(): void
/// ```
pub fn note_that_a_window_was_made() {
    // What:     `.replace(false)` writes `false` and answers what stood there.
    // Why:      Only the first window writes the line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!beforeTheFirstWindow) return; beforeTheFirstWindow = false;
    // ```
    if BEFORE_THE_FIRST_WINDOW.replace(false) {
        // `format!` builds the line; the `!` marks a macro, code that writes code.
        write_line(&format!(
            "picker: the first window is made; Slint's fonts hold {} families",
            families_slint_holds()
        ));
    }
}

/// What:
///     How many font families Slint's collection of this thread holds,
///     or zero when Slint cannot be reached.
///     `usize` is a count (not `i32`).
/// Why:
///     The lines say what a window really had,
///     which the tests read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function familiesSlintHolds(): number
/// ```
fn families_slint_holds() -> usize {
    // What:     `slint::private_unstable_api::ensure_context()` answers Slint's state of this thread.
    //           `.map_or(0, |context| ...)` is "0 on failure, else what the closure makes of the value".
    //           `.font_context().borrow_mut()` borrows its fonts; `.family_names().count()` counts the names.
    // Why:      This is the collection the windows draw with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ensureContext().fontContext.collection.familyNames().length;
    // ```
    return slint::private_unstable_api::ensure_context().map_or(0, |context| {
        return context
            .font_context()
            .borrow_mut()
            .collection
            .family_names()
            .count();
    });
}

/// What:
///     Waits for the loading thread if it has to,
///     and gives Slint the collection with every system font.
///     Without a thread,
///     or with one that failed,
///     loads them here.
/// Why:
///     From now on Slint's fonts are what they were before this file existed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function putEveryFontInPlace(loading?: Promise<EveryFont>): Promise<void>
/// ```
fn put_every_font_in_place(loading: Option<JoinHandle<EveryFont>>) {
    // What:     `.and_then(|thread| thread.join().ok())` waits for the thread and takes its result, or nothing
    //           when it panicked; `.unwrap_or_else(load_every_font)` calls the function when there is nothing.
    // Why:      A window with a missing character is the one failure that must not happen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const every = (await loading?.catch(() => undefined)) ?? loadEveryFont();
    // ```
    let every = loading
        .and_then(|thread| return thread.join().ok())
        .unwrap_or_else(load_every_font);
    // What:     `match` on the `Result`: Slint's state, or why there is none.
    // Why:      Without it there is nothing to give the fonts to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { context = ensureContext(); } catch (error) { writeLine(...); return; }
    // ```
    match slint::private_unstable_api::ensure_context() {
        Ok(context) => {
            // What:     `.borrow_mut()` borrows Slint's fonts to be changed; its two fields are replaced, and
            //           `clear_registered_static_fonts` makes Slint forget the fonts it had chosen.
            // Why:      Slint has no public way to add the system's fonts later; this is the collection it
            //           draws with.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // context.fontContext.collection = every.collection;
            // ```
            let mut fonts = context.font_context().borrow_mut();
            fonts.collection = every.collection;
            fonts.source_cache = every.source_cache;
            fonts.clear_registered_static_fonts();
        }
        Err(error) => {
            write_line(&format!("picker: Slint's fonts cannot be reached: {error}"));
            return;
        }
    }
    write_line(&format!(
        "picker: every system font is in place; Slint's fonts hold {} families",
        families_slint_holds()
    ));
}

/// What:
///     Waits for the loading thread,
///     when one still runs.
/// Why:
///     The program's end must not find that thread still reading fonts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function finishLoading(): Promise<void>
/// ```
fn finish_loading() {
    // `.and_then` chains two "a value or nothing" steps: the state, then its thread.
    let loading = INTERFACE_FONT_ONLY
        .with_borrow_mut(|state| return state.take().and_then(|only| return only.loading));
    if let Some(thread) = loading
        && thread.join().is_err()
    {
        write_line("picker: the thread loading every system font failed");
    }
}

/// The tests of this file stand beside it.
#[cfg(test)]
#[path = "fonts_of_picker_windows_tests.rs"]
mod fonts_of_picker_windows_tests;
