//! The shortcuts of the window tests:
//! which keys to press and which chord text to expect,
//! both read from the player's own binding table for the keyboard map in use.

/// What:
/// `use music_player::keymap::{...};` brings the map and action enums from the library crate.
/// Why:
/// each helper names an action and asks which map is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KeyboardPlatform, ShortcutAction } from "./keymap";
/// ```
use music_player::keymap::{
    KeyboardPlatform,
    ShortcutAction,
};

/// What:
/// `use music_player::keymap_bindings::{...};` brings the table's row type and lookup,
/// the modifiers a row lists,
/// the held flags,
/// the key labels and the chord text writer.
/// Why:
/// the tests take keys and shown text from the player's own table,
/// so they are right on each system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Binding, HeldModifiers, Modifier, bindingFor, keyLabel, shortcutText } from "./keymapBindings";
/// ```
use music_player::keymap_bindings::{
    Binding,
    HeldModifiers,
    Modifier,
    binding_for,
    key_label,
    shortcut_text,
};

/// What:
/// `use crate::AppWindow;` brings the player's window type.
/// Why:
/// a chord is pressed into a window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AppWindow } from "./app";
/// ```
use crate::AppWindow;

/// What:
/// `use crate::ui_test_support::chord;` brings the helper that holds modifiers around a key tap.
/// Why:
/// `press` presses a table row through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chord } from "./uiTestSupport";
/// ```
use crate::ui_test_support::chord;

/// What:
/// `on_each_keyboard` runs `body` once for each keyboard map,
/// with the player reading that map while it runs,
/// each on a thread of its own.
/// `impl Fn() + Sync` is a function or closure that takes nothing,
/// can be called more than once,
/// and may be read from another thread.
/// Why:
/// a test of a shortcut then covers the Mac's keys on Linux and the other way round.
/// The window keeps state per thread (the half of a double Shift,
/// the held badges),
/// so a second run on one thread would start where the first ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const onEachKeyboard = (body: () => void) => { for (const map of ALL) runInFreshWorker(map, body); };
/// ```
pub(crate) fn on_each_keyboard(body: impl Fn() + Sync) {
    for keyboard in KeyboardPlatform::ALL {
        // What:     `eprintln!` writes a line to the error stream, which the test runner shows for a failed test.
        // Why:      A failure names the map it happened on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error(`keyboard map: ${keyboard}`);
        // ```
        eprintln!("keyboard map: {}", keyboard.stored_name());
        // What:     `std::thread::scope` starts threads that may borrow from this function and waits for them before
        //           it returns. `|scope| { ... }` is a closure given the handle that starts them, and `&body` lends the
        //           test body to the new thread.
        // Why:      Each map gets a fresh thread, and a failed assertion there fails this test when the scope ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await runInWorker(() => { choose(keyboard); body(); });
        // ```
        std::thread::scope(|scope| {
            scope.spawn(|| {
                crate::ui_keys::choose_test_platform(Some(keyboard));
                body();
            });
        });
    }
}

/// What:
/// `row_of` finds the table row of `action` on the map the player reads now.
/// `&'static Binding` is a read-only borrow of a row that lives as long as the program.
/// Why:
/// every helper here starts from that row,
/// and a missing row is a broken test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rowOf = (action: ShortcutAction): Binding => bindingFor(action, platform()) ?? fail();
/// ```
fn row_of(action: ShortcutAction) -> &'static Binding {
    // What:     `.expect("...")` takes the value out of the `Option` or stops the test with that message.
    // Why:      A test that names an action without a chord on this map is wrong.
    return binding_for(action, crate::ui_keys::platform())
        .expect("the action has a chord on this map");
}

/// What:
/// `modifier_keys` names the keys a test holds for a chord of `action`,
/// as the test backend spells them.
/// Slint reports a Mac's Command key as `Control` and its Control key as `Meta`.
/// Why:
/// the primary modifier is therefore `Ctrl` on each map,
/// and only the literal Control of D102 is `Meta` on a Mac.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const modifierKeys = (action: ShortcutAction): string[] => rowOf(action).modifiers.map(slintName);
/// ```
pub(crate) fn modifier_keys(action: ShortcutAction) -> Vec<&'static str> {
    let mac = crate::ui_keys::platform() == KeyboardPlatform::Mac;
    // What:     `.iter().map(|modifier| ...).collect()` turns each listed modifier into a name and gathers the names
    //           into a new list; `match` picks the name by the modifier.
    // Why:      `chord` takes the names in the order they are pressed.
    return row_of(action)
        .modifiers
        .iter()
        .map(|modifier| {
            return match modifier {
                Modifier::Primary => "Ctrl",
                Modifier::Ctrl => {
                    if mac {
                        "Meta"
                    } else {
                        "Ctrl"
                    }
                }
                Modifier::Alt => "Alt",
                Modifier::Shift => "Shift",
            };
        })
        .collect();
}

/// What:
/// `action_key` names the key of `action`'s chord as `key_text` reads it:
/// the table says `ArrowLeft` where the helpers say `Left`.
/// Why:
/// the chord is pressed with the names the other tests use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const actionKey = (action: ShortcutAction) => rowOf(action).keys[0].replace(/^Arrow/, "");
/// ```
pub(crate) fn action_key(action: ShortcutAction) -> &'static str {
    let name: &'static str = row_of(action).keys[0];
    // What:     `.strip_prefix("Arrow")` gives the rest of the text when it starts so, and `.unwrap_or(name)` keeps the
    //           whole name when it does not.
    // Why:      `ArrowLeft` becomes `Left`.
    return name.strip_prefix("Arrow").unwrap_or(name);
}

/// What:
/// `press` holds the modifiers of `action`'s chord,
/// taps its key and releases them.
/// Why:
/// a test then presses what a person presses on that system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const press = (app, action) => chord(app, modifierKeys(action), actionKey(action));
/// ```
pub(crate) fn press(
    app: &AppWindow,
    action: ShortcutAction,
) {
    // What:     `&modifier_keys(action)` lends the new list to `chord` without giving it away.
    // Why:      `chord` only reads the names.
    chord(app, &modifier_keys(action), action_key(action));
}

/// What:
/// `shown` is the chord text of `action` as tooltips and menu rows write it on the map read now.
/// `String` is an owned text.
/// Why:
/// the expected text is `⌘F` on a Mac and `Ctrl+F` elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shown = (action: ShortcutAction): string => shortcutText(action, platform());
/// ```
pub(crate) fn shown(action: ShortcutAction) -> String {
    return shortcut_text(action, crate::ui_keys::platform());
}

/// What:
/// `badge_under_primary` is the badge `action`'s control should draw while only the primary modifier is held
/// (Control,
/// or Command on a Mac):
/// its key label when the table's chord needs exactly that,
/// else nothing.
/// Why:
/// which badges that key shows differs between the maps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const badgeUnderPrimary = (action) => sameFlags(rowOf(action).required(platform()), primaryOnly) ? keyLabel(rowOf(action).keys[0]) : "";
/// ```
pub(crate) fn badge_under_primary(action: ShortcutAction) -> String {
    let platform = crate::ui_keys::platform();
    let mac = platform == KeyboardPlatform::Mac;
    // What:     `HeldModifiers { ... }` builds the record of the four modifier flags.
    // Why:      The row answers which flags it needs in the same record.
    let primary = HeldModifiers {
        ctrl: !mac,
        meta: mac,
        alt: false,
        shift: false,
    };
    let row = row_of(action);
    // What:     `String::new()` is an empty owned text.
    // Why:      A control whose chord needs other keys draws no badge.
    return if row.required(platform) == primary {
        key_label(row.keys[0])
    } else {
        String::new()
    };
}
