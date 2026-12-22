//! The shared grab rules and per-caller state of the Orca keyboard monitor.
//!
//! The D-Bus interface thread records each caller's watch and grab settings here,
//!  and the compositor thread consults them for every injected key.
//! The rules follow the `org.freedesktop.a11y.KeyboardMonitor` contract:
//!  watched keys are reported,
//!  grabbed modifiers grab themselves and keys pressed while held,
//!  exact keystroke pairs are grabbed,
//!  and a full grab consumes every key.

/// Imports the shared collections and lock types.
use std::{
    collections::{
        HashMap,
        HashSet,
    },
    sync::{
        Mutex,
        MutexGuard,
        PoisonError,
    },
};

/// Imports the bounded process-tree checks used to authorize the caller.
use crate::process_tree::{
    process_belongs_to_roots,
    process_is_named_descendant,
};

/// The sandbox roots allowed to call the interface,
///  with the session process used for the early fallback check.
///
/// What:
///      `pub struct AllowedOrcaRoots { roots: Vec<u32>, session_pid: u32 }`.
/// Why:
///       The service must exist before Orca starts,
///  while the `bubblewrap` process number is recorded immediately after the start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AllowedOrcaRoots = { roots: number[]; sessionPid: number };
/// ```
#[derive(Debug)]
pub struct AllowedOrcaRoots {
    /// The `bubblewrap` and supervisor process numbers of this session's Orca sandbox.
    roots: Vec<u32>,
    /// This session process,
    /// used only while `roots` is still empty.
    session_pid: u32,
}

/// Creating and filling the allowed process roots.
impl AllowedOrcaRoots {
    /// Creates an empty root set for `session_pid`.
    ///
    /// What:
    ///      `pub fn new(session_pid: u32) -> Self`.
    /// Why:
    ///       Before Orca starts the service can still recognize its own Orca by name under the session.
    #[must_use]
    pub fn new(session_pid: u32) -> Self {
        return Self {
            roots: Vec::new(),
            session_pid,
        };
    }

    /// Records the sandbox root process numbers of the started Orca.
    ///
    /// What:
    ///      `pub fn set_roots(&mut self, roots: Vec<u32>)`.
    /// Why:
    ///       From here on only processes under those sandbox roots may use the interface.
    pub fn set_roots(
        &mut self,
        roots: Vec<u32>,
    ) {
        self.roots = roots;
    }

    /// Answers whether `pid` is the sandboxed Orca of this session.
    ///
    /// What:
    ///      `fn allows(&self, pid: u32) -> bool`.
    /// Why:
    ///       An outsider on the private bus must never reach Orca's keyboard monitor,
    ///  and a host Orca from another session must not be mistaken for this one.
    pub(super) fn allows(
        &self,
        pid: u32,
    ) -> bool {
        if !self.roots.is_empty() {
            return process_belongs_to_roots(pid, &self.roots);
        }
        return process_is_named_descendant(pid, crate::orca_process::ORCA_NAME, self.session_pid);
    }
}

/// One key event as the D-Bus `KeyEvent` signal carries it.
///
/// What:
///      `pub struct KeyEventData { pub released: bool, pub state: u32, pub keysym: u32, pub unichar: u32, pub keycode: u16 }`.
///  A copied record of one press or release,
///  in the field order the signal declares.
/// Why:
///       The compositor's key filter extracts it from xkb and the service emits it without borrowing
///  the keyboard state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeyEventData = { released: boolean; state: number; keysym: number; unichar: number; keycode: number };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyEventData {
    /// Whether this is a key release.
    pub released: bool,
    /// Effective xkb modifier mask.
    pub state: u32,
    /// XKB keysym of the key.
    pub keysym: u32,
    /// Unicode code point of the key,
    /// or zero when it has none.
    pub unichar: u32,
    /// XKB keycode (evdev plus eight).
    pub keycode: u16,
}

/// One keystroke grab from `SetKeyGrabs`.
///
/// What:
///      `struct KeyStroke { keysym: u32, modifiers: u32 }`.
/// Why:
///       Orca matches an exact keysym and modifier mask pair,
///  and the service stores the pairs until the next `SetKeyGrabs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeyStroke = { keysym: number; modifiers: number };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct KeyStroke {
    /// XKB keysym of the non-modifier key.
    keysym: u32,
    /// Modifier mask required for this keystroke.
    modifiers: u32,
}

/// One connected caller's watch and grab settings.
///
/// What:
///      `struct MonitorClient { ... }`.
///  Holds whether the caller watches every key or grabbed the whole keyboard,
///  its grabbed modifier keysyms,
///  its keystroke pairs,
///  and the grabbed modifiers currently down.
/// Why:
///       `SetKeyGrabs` replaces only the caller's grabs,
///  and releases depend on which grabbed modifier is still held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MonitorClient = { watched: boolean; grabbed: boolean; modifiers: number[]; keystrokes: KeyStroke[]; pressedModifiers: Set<number> };
/// ```
#[derive(Debug, Default)]
pub(super) struct MonitorClient {
    /// Whether `WatchKeyboard` is active.
    pub(super) watched: bool,
    /// Whether `GrabKeyboard` is active.
    pub(super) grabbed: bool,
    /// Grabbed modifier keysyms from the last `SetKeyGrabs`.
    modifiers: Vec<u32>,
    /// Grabbed keystroke pairs from the last `SetKeyGrabs`.
    keystrokes: Vec<KeyStroke>,
    /// Grabbed modifier keysyms currently held down.
    pressed_modifiers: HashSet<u32>,
    /// Keycodes whose press was grabbed and whose release has not arrived.
    grabbed_keycodes: HashSet<u16>,
}

/// Updating one caller's grabs and deciding what one key event does.
impl MonitorClient {
    /// Replaces the caller's grab lists and forgets held modifiers.
    ///
    /// What:
    ///      `fn set_key_grabs(&mut self, modifiers: Vec<u32>, keystrokes: Vec<(u32, u32)>)`.
    /// Why:
    ///       `SetKeyGrabs` replaces the previous grabs,
    ///  and a held modifier from an old grab must not swallow keys after the replacement.
    pub(super) fn set_key_grabs(
        &mut self,
        modifiers: Vec<u32>,
        keystrokes: Vec<(u32, u32)>,
    ) {
        self.modifiers = modifiers;
        self.keystrokes.clear();
        for (keysym, modifier_mask) in keystrokes {
            self.keystrokes.push(KeyStroke {
                keysym,
                modifiers: modifier_mask,
            });
        }
        self.pressed_modifiers.clear();
    }

    /// Answers whether one keystroke pair exactly matches this event.
    ///
    /// What:
    ///      `fn matches_keystroke(&self, keysym: u32, state: u32) -> bool`.
    /// Why:
    ///       `libatspi` sends one pair per lock-modifier combination,
    ///  so an exact compare covers every Caps Lock and Num Lock state.
    fn matches_keystroke(
        &self,
        keysym: u32,
        state: u32,
    ) -> bool {
        for stroke in &self.keystrokes {
            if stroke.keysym == keysym && stroke.modifiers == state {
                return true;
            }
        }
        return false;
    }

    /// Updates held grabbed modifiers and reports whether to emit and consume the event.
    ///
    /// What:
    ///      `fn note_key(&mut self, event: KeyEventData) -> (bool, bool)`.
    ///  The first answer says whether the caller receives `KeyEvent`;
    ///  the second says whether the hosted app must not receive the key.
    /// Why:
    ///       A grabbed modifier grabs itself and every key pressed while it is down,
    ///  a full grab consumes every key,
    ///  and watching reports every key without consuming it.
    pub(super) fn note_key(
        &mut self,
        event: KeyEventData,
    ) -> (bool, bool) {
        let mut is_modifier = false;
        for modifier in &self.modifiers {
            if *modifier == event.keysym {
                is_modifier = true;
                break;
            }
        }
        if is_modifier {
            if event.released {
                self.pressed_modifiers.remove(&event.keysym);
            } else {
                self.pressed_modifiers.insert(event.keysym);
            }
        }
        let modifier_held = !self.pressed_modifiers.is_empty();
        let matched = self.matches_keystroke(event.keysym, event.state);
        // A release goes where its press went: deciding it from the current grabs would swallow the
        // release of a key the app holds, or hand the app a release it never saw pressed.
        let grabbed = if event.released {
            self.grabbed_keycodes.remove(&event.keycode)
        } else if self.grabbed || is_modifier || modifier_held || matched {
            self.grabbed_keycodes.insert(event.keycode);
            true
        } else {
            self.grabbed_keycodes.remove(&event.keycode);
            false
        };
        let report = self.watched || grabbed;
        return (report, grabbed);
    }
}

/// The per-caller monitor state shared with the D-Bus service object.
///
/// What:
///      `struct MonitorState { clients: HashMap<String, MonitorClient> }`.
/// Why:
///       D-Bus callers register and change grabs on the service connection while the compositor
///  thread filters keys on its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MonitorState = { clients: Map<string, MonitorClient> };
/// ```
#[derive(Debug, Default)]
pub(super) struct MonitorState {
    /// Caller states keyed by D-Bus unique name.
    pub(super) clients: HashMap<String, MonitorClient>,
}

/// Locks the monitor state and recovers it after a panic in an earlier holder.
pub(super) fn lock_monitor_state(state: &Mutex<MonitorState>) -> MutexGuard<'_, MonitorState> {
    return state.lock().unwrap_or_else(PoisonError::into_inner);
}
