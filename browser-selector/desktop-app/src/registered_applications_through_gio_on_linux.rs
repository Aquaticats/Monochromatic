//! The applications the desktop has registered for web addresses,
//! listed and opened through GIO,
//! the library Linux desktops keep that register with.

/// A map kept in the order of its keys.
/// What:
///     `BTreeMap` is a map whose entries are walked in the order of the keys.
///     Its sibling `HashMap` walks them in no fixed order.
/// Why:
///     The same applications are listed in the same order every time,
///     and one that handles two schemes is listed once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `new Map()`, sorted by key before walking.
/// ```
use std::collections::BTreeMap;
/// An owned path.
/// What:
///     `PathBuf` is a command line's text GIO gives as a path.
/// Why:
///     A desktop entry's command line travels with the row made from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The methods GIO adds to a registered application.
/// What:
///     `AppInfoExt` is the trait (a set of methods,
///     like a TS interface) with `id`,
///     `display_name`,
///     `launch_uris` and the rest.
///     A method of a trait can be called only where the trait is imported.
/// Why:
///     Every question about an application goes through one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AppInfo } from 'gio';
/// ```
use gio::prelude::AppInfoExt;

/// What:
///     The desktop file name of this picker.
///     `&str` is borrowed text,
///     the sibling of the owned `String`.
/// Why:
///     The picker must not offer itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SELECTOR_ID = 'monochromatic.browser-selector.desktop';
/// ```
const SELECTOR_ID: &str = "monochromatic.browser-selector.desktop";

/// What:
///     One application the desktop can open a web address with.
///     `struct` is a record;
///     `pub` offers it,
///     and its fields stay private to this file.
///     `#[derive(Clone, PartialEq, Eq)]` lets it be copied with `.clone()` and compared with `==`.
/// Why:
///     Other files hold and open one without knowing how this system registers applications,
///     and the server sees whether a new GIO map changes the browser list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type RegisteredApplication = { identifier: string; name: string; commandline?: string };
/// ```
#[derive(Clone, PartialEq, Eq)]
pub struct RegisteredApplication {
    /// The name the application is registered under,
    /// which finds it again.
    /// What:
    ///     `String` is owned UTF-8 text,
    ///     the sibling of the borrowed `&str`.
    identifier: String,
    /// The name shown to people.
    name: String,
    /// The command line its desktop entry declares,
    /// when it has one.
    commandline: Option<PathBuf>,
}

/// What a picker asks of a registered application.
impl RegisteredApplication {
    /// What:
    ///     Lends the registered name.
    ///     `&self` is `this` lent to read,
    ///     and `-> &str` borrows the text from it.
    /// Why:
    ///     The server names the application to the program that opens it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// identifier(): string
    /// ```
    pub fn identifier(&self) -> &str {
        return &self.identifier;
    }

    /// What:
    ///     The name shown to people.
    ///     `.to_string()` copies it into owned text.
    /// Why:
    ///     A row of the picker carries it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// name(): string
    /// ```
    pub fn name(&self) -> String {
        return self.name.clone();
    }

    /// What:
    ///     Lends the command line its desktop entry declared.
    ///     `pub(crate)` offers it to the other files of this crate only.
    /// Why:
    ///     The row is kept in memory and crossed between threads;
    ///     a GIO object cannot cross a thread.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// commandline(): string | undefined
    /// ```
    pub(crate) fn commandline(&self) -> Option<&Path> {
        return self.commandline.as_deref();
    }

    /// What:
    ///     Asks the desktop to open `address` with this application,
    ///     as the application's own desktop entry says to start it.
    ///     `anyhow::Result<()>` is "done,
    ///     or any failure with its explanation";
    ///     `()` is "no value".
    /// Why:
    ///     An entry can name a wrapper,
    ///     field codes or a start over the session bus,
    ///     which only the desktop's own start handles.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// open(address: string): void // throws when the desktop refuses
    /// ```
    pub fn open(
        &self,
        address: &str,
    ) -> anyhow::Result<()> {
        // What:     `launch_uris(&[address], ...)` lends a list of one address. `gio::AppLaunchContext::NONE`
        //           passes no extra start-up information. `?` returns the failure to the caller at once.
        // Why:      This is GIO's own launch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.application.launchUris([address]);
        // ```
        let application = app_info_with_identifier(&self.identifier).ok_or_else(|| {
            return anyhow::anyhow!(
                "The application {} is no longer registered.",
                self.identifier
            );
        })?;
        application.launch_uris(&[address], gio::AppLaunchContext::NONE)?;
        // What:     `if let Ok(bus) = ...` runs the block only when the session bus could be reached.
        //           `gio::Cancellable::NONE` passes no way to cancel. `flush_sync` returns once every waiting
        //           message has been written to the bus.
        // Why:      An application started by a message would not start if this program ended before the message
        //           left. Without a session bus no such message exists.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (bus !== undefined) await bus.flush();
        // ```
        if let Ok(bus) = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE) {
            bus.flush_sync(gio::Cancellable::NONE)?;
        }
        return Ok(());
    }
}

/// What:
///     GIO's own object for the application registered under `identifier`.
/// Why:
///     Opening through the desktop needs GIO's object,
///     which cannot be kept in a list shared between threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function appInfoWithIdentifier(identifier: string): AppInfo | undefined;
/// ```
fn app_info_with_identifier(identifier: &str) -> Option<gio::AppInfo> {
    for scheme in ["x-scheme-handler/http", "x-scheme-handler/https"] {
        for candidate in gio::AppInfo::all_for_type(scheme) {
            if candidate
                .id()
                .is_some_and(|id| return id.as_str() == identifier)
            {
                return Some(candidate);
            }
        }
    }
    return None;
}

/// What:
///     Every application registered for web links that may be shown,
///     keyed by its registered name.
/// Why:
///     HTML files are also handled by editors;
///     only the handlers of `http` and `https` are browsers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function webBrowsers(): Map<string, RegisteredApplication>;
/// ```
pub fn web_browsers() -> BTreeMap<String, RegisteredApplication> {
    // `BTreeMap::new()` is an empty map and `let mut` allows the loop to fill it.
    let mut browsers = BTreeMap::new();
    // What:     `for scheme in [...]` walks a fixed list.
    // Why:      A browser may register for one of the two only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const scheme of ['x-scheme-handler/http', 'x-scheme-handler/https']) { }
    // ```
    for scheme in ["x-scheme-handler/http", "x-scheme-handler/https"] {
        for application in gio::AppInfo::all_for_type(scheme) {
            // What:     `let Some(id) = ... else { continue };` takes the name out of an `Option`, Rust's "a value
            //           or nothing", or goes to the next application.
            // Why:      An application without a registered name cannot be found again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const id = application.getId(); if (id === undefined) continue;
            // ```
            let Some(id) = application.id() else {
                continue;
            };
            // `||` is "or", as in TS; the picker leaves out itself, hidden entries and ones that take no address.
            if id == SELECTOR_ID || !application.should_show() || !application.supports_uris() {
                continue;
            }
            // What:     `.to_string()` copies GIO's text into owned text; `.insert` puts the entry into the map.
            // Why:      The same name found under both schemes is one entry.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // browsers.set(id, { identifier: id, application });
            // ```
            let name = application.display_name().to_string();
            let commandline = application.commandline();
            browsers.insert(
                id.to_string(),
                RegisteredApplication {
                    identifier: id.to_string(),
                    name,
                    commandline,
                },
            );
        }
    }
    return browsers;
}

/// What:
///     The application registered under `identifier`,
///     or nothing.
///     `Option<RegisteredApplication>` is "an application or nothing".
/// Why:
///     The program that opens a chosen application is told its name only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function withIdentifier(identifier: string): RegisteredApplication | undefined;
/// ```
pub fn with_identifier(identifier: &str) -> Option<RegisteredApplication> {
    // `.remove(identifier)` takes the entry out of the map and hands it to the caller.
    return web_browsers().remove(identifier);
}
