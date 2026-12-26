//! The sealed name of the selected track,
//! asked for early and taken when it comes,
//! and the sealed name of a stored session,
//! opened without waiting.
//!
//! The peak cache's thread seals and opens these names,
//! and it also looks at music files,
//! so a drive that hangs holds it.
//! The controller therefore asks it and goes on.
//! Only quitting waits,
//! and for a short,
//! stated time.

/// Import paths.
/// What:
///     `Path` is a borrowed file path and `PathBuf` an owned one.
/// Why:
///     Names are asked for by track path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the receiving end of a one-answer channel.
/// What:
///     `Receiver<T>` gets what another thread sends.
/// Why:
///     The answer is looked for later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A Promise<T> whose state can be asked without awaiting it.
/// ```
use std::sync::mpsc::Receiver;
/// Import a length of time.
/// What:
///     `Duration` is a span of time.
/// Why:
///     The wait at quit has a stated length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; // milliseconds
/// ```
use std::time::Duration;

/// Import the controller.
/// What:
///     `Controller` is the player's state and commands.
/// Why:
///     This file adds the late selection of a restored track to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Controller } from './controller';
/// ```
use crate::controller::Controller;
/// Import the handle of the peak cache.
/// What:
///     `CacheHandle` sends requests to the cache's thread.
/// Why:
///     The names are sealed and opened there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CacheHandle } from './peakcache';
/// ```
use crate::peakcache::CacheHandle;

/// How long quitting waits for the sealed name:
/// a quarter of a second.
/// Why:
///     A person does not notice it,
/// and a cache that answers at all answers far sooner.
///     After it the session is stored without a name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QUIT_SEAL_PATIENCE = 250;
/// ```
pub(crate) const QUIT_SEAL_PATIENCE: Duration = Duration::from_millis(250);

/// What the cache has said about one track's sealed name.
/// What:
///     `enum` is a tagged union;
/// `Sealed` carries the text.
/// Why:
///     "cannot seal" and "has not answered yet" must be handled differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Sealing = { kind: 'sealed'; hex: string } | { kind: 'refused' } | { kind: 'notYet' };
/// ```
pub(crate) enum Sealing {
    /// The sealed name,
    /// as hexadecimal text.
    Sealed(
        /// The hexadecimal text.
        String,
    ),
    /// The cache answered that it cannot seal now.
    Refused,
    /// No answer yet.
    NotYet,
}

/// The one request for a sealed name that is kept.
/// What:
///     `#[derive(Default)]` writes the empty value.
///     `Option<T>` is a value or nothing.
/// Why:
///     Only the selected track's name is ever needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SealedSelection = { path: string; sealed?: string; pending?: Promise<Uint8Array | undefined>; wanted: boolean };
/// ```
#[derive(Default)]
pub(crate) struct SealedSelection {
    /// The path the answer or the request is about.
    path: PathBuf,
    /// The sealed name of that path once it came.
    sealed: Option<String>,
    /// The request on its way.
    pending: Option<Receiver<Option<Vec<u8>>>>,
    /// Whether the request on its way was sent for a store,
    /// and not only ahead of one.
    wanted: bool,
}

/// What:
///     `impl SealedSelection` holds its methods.
/// Why:
///     Asking and taking are its two acts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods of class SealedSelection.
/// ```
impl SealedSelection {
    /// Ask for a track's sealed name ahead of the need,
    /// without waiting.
    /// What:
    ///     `&CacheHandle` and `&Path` are lent for this call.
    /// Why:
    ///     A pause and a quit then find the name already here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ask(cache: CacheHandle, path: string): void
    /// ```
    pub(crate) fn ask(
        &mut self,
        cache: &CacheHandle,
        path: &Path,
    ) {
        // The same path with a name or a request on its way needs nothing.
        if self.path == path && (self.sealed.is_some() || self.pending.is_some()) {
            return;
        }
        self.send(cache, path, false);
    }

    /// Send one request and forget the earlier one.
    fn send(
        &mut self,
        cache: &CacheHandle,
        path: &Path,
        wanted: bool,
    ) {
        // `to_path_buf()` makes an owned copy of the borrowed path.
        self.path = path.to_path_buf();
        // `None` is "no name yet".
        self.sealed = None;
        // `std::thread::current()` names this thread, so the answer can wake it.
        self.pending = cache.ask_to_seal(path, std::thread::current());
        self.wanted = wanted;
    }

    /// The sealed name of a track,
    /// as far as the cache has answered.
    /// What:
    ///     `patience` is how long to wait for the answer;
    /// zero means only look.
    /// Why:
    ///     A pause looks;
    /// a quit waits shortly.
    ///     A name of another track is never returned.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// take(cache: CacheHandle, path: string, patience: number): Sealing
    /// ```
    pub(crate) fn take(
        &mut self,
        cache: &CacheHandle,
        path: &Path,
        patience: Duration,
    ) -> Sealing {
        if self.path != path || (self.sealed.is_none() && self.pending.is_none()) {
            self.send(cache, path, true);
        }
        // `loop` runs at most twice: an early refusal is asked again, because the keystore may be open by now.
        loop {
            // `if let Some(name) = &self.sealed` runs when the name is here; `.clone()` copies it out.
            if let Some(name) = &self.sealed {
                return Sealing::Sealed(name.clone());
            }
            // No request means the cache's thread is gone, which is a refusal.
            let Some(receiver) = self.pending.as_ref() else {
                return Sealing::Refused;
            };
            // What:     `recv_timeout` waits up to `patience` for the answer.
            // Why:      With zero it only looks.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const answer = await Promise.race([pending, timeout(patience)]);
            // ```
            let answer: Option<Vec<u8>> = match receiver.recv_timeout(patience) {
                Ok(bytes) => bytes,
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => return Sealing::NotYet,
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => None,
            };
            self.pending = None;
            // What:     `match` on the optional bytes turns them into hexadecimal text.
            // Why:      The session file holds text.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (answer) sealed = toHex(answer);
            // ```
            match answer {
                Some(bytes) => self.sealed = Some(crate::peakcache::encode_hex(&bytes)),
                None if self.wanted => return Sealing::Refused,
                None => self.send(cache, path, true),
            }
        }
    }

    /// Whether the slot is about this path.
    pub(crate) fn is_about(
        &self,
        path: &Path,
    ) -> bool {
        return self.path == path;
    }
}

/// A stored session's sealed track that the cache has not opened yet.
/// What:
///     `struct` is a record.
/// Why:
///     The list is shown while the name is being opened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PendingSelection = {
///   generation: bigint; position: number; unanswered: string[]; opened: Promise<string | undefined>;
/// };
/// ```
pub(crate) struct PendingSelection {
    /// The restore that asked,
    /// so that a later one ignores this answer.
    pub(crate) generation: u64,
    /// The saved position in seconds.
    pub(crate) position: f64,
    /// The paths the restore's walk got no answer about.
    /// A track at or below one of them is not in the list,
    /// though nobody said that it is gone.
    pub(crate) unanswered: std::collections::HashSet<PathBuf>,
    /// Where the opened name arrives.
    pub(crate) opened: Receiver<Option<Vec<u8>>>,
}

/// What:
///     `impl Controller` adds methods to the controller from this file.
/// Why:
///     The answers are taken on the controller's thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // More methods of class Controller.
/// ```
impl Controller {
    /// Take what the cache has answered since the last tick.
    /// Why:
    ///     A restored track is selected and a waiting listening state is stored.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pollSealedNames(): boolean
    /// ```
    pub(crate) fn poll_sealed_names(&mut self) -> bool {
        // `take()` moves the waiting state out; storing puts it back if the name is still missing.
        if let Some(state) = self.listening_unsealed.take() {
            let relative: PathBuf = crate::music_folder_library_service::path_from_below_root(
                Path::new(""),
                &state.path,
            );
            // A state of a track that is no longer selected is left: a newer one follows.
            if self.sealed_selection.is_about(&relative) {
                // A cache still being given its listing may refuse: the state then waits
                // rather than being written again at every look here.
                if self.music_folder_start.wake_feed.is_some()
                    && !matches!(
                        self.sealed_selection
                            .take(&self.peaks, &relative, Duration::ZERO),
                        Sealing::Sealed(_)
                    )
                {
                    self.listening_unsealed = Some(state);
                } else {
                    self.store_listening_state_in_session(&state);
                }
            }
        }
        return self.poll_selection_open();
    }

    /// Select the restored track once its name is open.
    fn poll_selection_open(&mut self) -> bool {
        // `let ... else` leaves when nothing is waiting.
        let Some(waiting) = self.selection_open.as_ref() else {
            return false;
        };
        // `try_recv` looks without waiting.
        let answer: Option<Vec<u8>> = match waiting.opened.try_recv() {
            Ok(bytes) => bytes,
            Err(std::sync::mpsc::TryRecvError::Empty) => return false,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => None,
        };
        let (generation, position): (u64, f64) = (waiting.generation, waiting.position);
        // `.take()` empties the slot and hands out the record that was in it.
        let unanswered: std::collections::HashSet<PathBuf> = match self.selection_open.take() {
            Some(taken) => taken.unanswered,
            None => std::collections::HashSet::new(),
        };
        // A later restore, or a track the person picked meanwhile, is left alone.
        if generation != self.restore_generation || self.queue.current_path().is_some() {
            return false;
        }
        // `from_utf8` turns bytes into text, or fails for bytes that are none.
        let Some(bytes) = answer else {
            return false;
        };
        let Ok(text) = String::from_utf8(bytes) else {
            return false;
        };
        let relative: PathBuf = PathBuf::from(text);
        // `match` picks the whole path under the library root.
        let path: PathBuf = match self.source_root.as_ref() {
            Some(root) if relative.is_relative() => root.join(relative),
            _ => relative,
        };
        self.list_the_restored_track_of_a_silent_drive(&path, &unanswered);
        self.select_restored_track(&path, position);
        return true;
    }
}
