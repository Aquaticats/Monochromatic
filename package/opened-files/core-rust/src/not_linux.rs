//! The stand-in for every system without this session bus:
//! macOS and Windows.
//! It compiles there and always answers that there is no bus,
//! so a start goes on as a program of its own.

/// Imports the owned path type of the start's files.
/// What:
///     `PathBuf` is an owned file path,
///     the sibling of the borrowed `Path`.
/// Why:
///     The shared entry point takes a list of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;
/// Imports the length of time of the bound.
/// What:
///     `Duration` is a length of time.
/// Why:
///     The shared entry point takes the bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; // milliseconds
/// ```
use std::time::Duration;

/// Imports what one open call says and what became of a start.
/// What:
///     `Opened` is the paths and the activation token;
///     `Started` is the three answers.
/// Why:
///     The stand-in's signatures name them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Opened, Started } from './lib';
/// ```
use crate::{
    Opened,
    Started,
};

/// What:
///     `Holder` is a name this system never takes.
///     It is a unit struct with no fields,
///     so no program can make one.
/// Why:
///     Signatures that mention `Holder` compile on every system unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Holder {}
/// ```
pub struct Holder;

/// Methods of the stand-in holder.
impl Holder {
    /// What:
    ///     `deliver_to` takes the callback and does nothing with it.
    ///     `deliver` is any callable that keeps the callback for later calls;
    ///     this stand-in never calls it.
    /// Why:
    ///     A program written for Linux compiles here without a `cfg` around its wiring.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// deliverTo(deliver: (opened: Opened) => void): void {}
    /// ```
    pub fn deliver_to(
        &self,
        _deliver: impl Fn(Opened) + Send + Sync + 'static,
    ) {
    }

    /// What:
    ///     `release_name` does nothing.
    /// Why:
    ///     A program calls it on quit on every system;
    ///     no name was taken here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// releaseName(): void {}
    /// ```
    pub fn release_name(&self) {}
}

/// What:
///     `install_macos_open_handler` does nothing on the systems without a bus or AppKit.
/// Why:
///     The player calls it on every system without a `cfg`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function installMacosOpenHandler(): Holder | undefined { return undefined; }
/// ```
pub(crate) fn install_macos_open_handler() -> Option<Holder> {
    // What:     `None` says there is no macOS delegate method on this system.
    // Why:      The call is shared with macOS without a `cfg` at the player's call site.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
///     `hand_over_or_serve` always answers `Started::Alone`.
///     `_app_id`,
///     `_paths` and `_bound` are the unused inputs of the shared signature.
/// Why:
///     macOS and Windows have no session bus of this kind;
///     a start there always goes on as its own program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handOverOrServe(appId: string, paths: string[], bound: number): Started { return { kind: 'alone' }; }
/// ```
pub(crate) fn hand_over_or_serve(
    _app_id: &str,
    _paths: &[PathBuf],
    _bound: Duration,
) -> Started {
    // What:     `Started::Alone` says this start is its own program and serves nobody.
    // Why:      There is no bus to ask for a name or to send files over.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'alone' };
    // ```
    return Started::Alone;
}
