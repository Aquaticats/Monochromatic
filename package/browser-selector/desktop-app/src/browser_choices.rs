//! The rows of the picker:
//! what each one is called
//! and what choosing it starts.
//!
//! Nothing here depends on how a system finds its browsers;
//! the file that finds them fills these types.

/// A piece of the operating system's text,
/// owned.
/// What:
///     `OsString` is an argument or a path,
///     which need not be valid Unicode.
///     Its siblings are `String` (always valid UTF-8) and the borrowed `OsStr`.
/// Why:
///     A profile's folder travels as an argument and is not promised to be UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::ffi::OsString;
/// An owned path.
/// What:
///     `PathBuf` is a path this value owns,
///     the sibling of the borrowed `Path`.
/// Why:
///     A row keeps its browser's path until it is chosen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::PathBuf;
/// Describe a process before starting it.
/// What:
///     `Command` collects a program's path and arguments before the process exists.
/// Why:
///     The picker that runs on its own starts a profile's browser itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::Command;

/// An application the desktop has registered,
/// from this crate.
/// What:
///     `crate::` starts a path at this crate's own top.
/// Why:
///     A plain browser row opens through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RegisteredApplication } from './registered_applications_through_gio_on_linux.ts';
/// ```
use crate::registered_applications::RegisteredApplication;

/// What:
///     One row:
///     its text and what choosing it does.
///     `struct` declares a record type;
///     `pub` offers it and its fields to other files.
/// Why:
///     A row's text and its action stay together,
///     so choosing by number cannot open the wrong browser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type Choice = { label: string; opening: Opening };
/// ```
pub struct Choice {
    /// The browser's name,
    /// with the profile's name for a profile row.
    /// What:
    ///     `String` is owned UTF-8 text,
    ///     the sibling of the borrowed `&str`.
    pub label: String,
    /// What choosing the row does.
    pub opening: Opening,
}

/// What:
///     The two ways a row opens an address.
///     An `enum` is a type whose value is exactly one of the listed cases,
///     a TS union of tagged records.
/// Why:
///     A profile needs the browser started with its own arguments;
///     a plain row needs the desktop's own start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type Opening =
///   | { kind: 'start-program'; program: string; arguments: string[]; profileFolder: string }
///   | { kind: 'application'; application: RegisteredApplication };
/// ```
pub enum Opening {
    /// Start a browser with a profile.
    StartProgram {
        /// The browser's program.
        program: PathBuf,
        /// What comes before the address:
        /// the desktop entry's own arguments and the profile's.
        /// What:
        ///     `Vec<OsString>` is an owned list of owned texts.
        arguments: Vec<OsString>,
        /// The profile's folder,
        /// which must still be there when the row is chosen.
        profile_folder: PathBuf,
    },
    /// Ask the desktop to open the address with a registered application.
    Application(
        /// The application the desktop starts.
        RegisteredApplication,
    ),
}

/// What:
///     `impl Choice { ... }` adds functions to the record,
///     as the body of a TS `class` does.
/// Why:
///     Opening belongs to the row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Choice { checkStillAvailable() { } open(address: string) { } }
/// ```
impl Choice {
    /// What:
    ///     Fails when the row's profile is gone.
    ///     `&self` is `this` lent to read;
    ///     `anyhow::Result<()>` is "fine,
    ///     or any failure with its explanation",
    ///     and `()` is "no value".
    /// Why:
    ///     A browser given a missing profile folder would make a new,
    ///     empty profile.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// checkStillAvailable(): void // throws when the profile folder is gone
    /// ```
    pub fn check_still_available(&self) -> anyhow::Result<()> {
        // What:     `if let Opening::StartProgram { profile_folder, .. } = &self.opening` runs the block only for
        //           that case and names the one value it needs; `..` skips the rest. `&self.opening` lends it.
        // Why:      Only a profile row has a folder to check.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.opening.kind === 'start-program') { }
        // ```
        if let Opening::StartProgram {
            profile_folder,
            ..
        } = &self.opening
        {
            // What:     `anyhow::ensure!` returns a failure with this text when the condition is false; the `!`
            //           marks a macro, code that writes code. `.is_dir()` asks whether the path is a folder.
            // Why:      The text is shown in the window.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!isDirectory(profileFolder)) throw new Error('The profile directory is no longer available.');
            // ```
            anyhow::ensure!(
                profile_folder.is_dir(),
                "The profile directory is no longer available."
            );
        }
        // What:     `Ok(())` is the success case of `Result` with no value.
        // Why:      Nothing stands in the way.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// What:
    ///     Opens `address` from this process.
    /// Why:
    ///     The picker that runs on its own does the starting itself.
    ///     The server instead tells its client what to start.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// open(address: string): void
    /// ```
    pub fn open(
        &self,
        address: &str,
    ) -> anyhow::Result<()> {
        // `?` returns the failure at once.
        self.check_still_available()?;
        // What:     `match &self.opening` picks the branch for the case the value is, as a `switch` on a tag does;
        //           the names inside the braces take the case's values out.
        // Why:      Each case starts the browser its own way.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (this.opening.kind) { }
        // ```
        match &self.opening {
            Opening::StartProgram {
                program,
                arguments,
                ..
            } => {
                // What:     `Command::new(program)` describes the process; `.args(arguments)` appends the list and
                //           `.arg(address)` one more; `.spawn()` starts it without waiting.
                // Why:      The browser gets each argument as it is, with no shell between.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // spawn(program, [...arguments, address], { detached: true });
                // ```
                Command::new(program).args(arguments).arg(address).spawn()?;
            }
            // The plain row uses the desktop's own start.
            Opening::Application(application) => application.open(address)?,
        }
        return Ok(());
    }
}
