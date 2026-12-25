//! Finds the browsers of a Linux desktop and makes the picker's rows:
//! one for each registered web browser,
//! and one for each profile of a Firefox or Helium installation.

/// A map kept in the order of its keys.
/// What:
///     `BTreeMap` is a map whose entries are walked in the order of the keys.
///     Its sibling `HashMap` walks them in no fixed order.
/// Why:
///     The Firefox installations are remembered by their registered names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `new Map()`.
/// ```
use std::collections::BTreeMap;
/// A piece of the operating system's text,
/// owned.
/// What:
///     `OsString` is an argument or a path,
///     which need not be valid Unicode.
///     Its sibling `String` is always valid UTF-8.
/// Why:
///     Arguments copied from a desktop entry are passed on as they are.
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
///     A found program's path is kept in the row.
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
///     like a TS interface) that gives an application `commandline`.
///     A method of a trait can be called only where the trait is imported.
/// Why:
///     A profile row is made from the entry's command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AppInfo } from 'gio';
/// ```
use gio::prelude::AppInfoExt;

/// A row of the picker,
/// from this crate.
/// What:
///     `crate::` starts a path at this crate's own top.
/// Why:
///     This file makes the rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Choice } from './browser_choices.ts';
/// ```
use crate::browser_choices::Choice;
/// What a row does when chosen.
/// What:
///     `Opening` is the `enum` of the two ways to open.
/// Why:
///     Each row is given one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Opening } from './browser_choices.ts';
/// ```
use crate::browser_choices::Opening;
/// The readers of browsers' own profile lists.
/// What:
///     The module `profiles` of this crate.
/// Why:
///     The names and folders of profiles come from them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as profiles from './profiles.ts';
/// ```
use crate::profiles;
/// The desktop's registered web browsers.
/// What:
///     The module `registered_applications` of this crate.
/// Why:
///     Each registered browser gets a row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as registeredApplications from './registered_applications_through_gio_on_linux.ts';
/// ```
use crate::registered_applications;

/// What:
///     A browser's program and the arguments its desktop entry puts before the address.
///     `#[derive(Clone)]` lets the record be copied with `.clone()`.
/// Why:
///     A wrapper can need those arguments to start the browser correctly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProfileLauncher = { program: string; fixedArguments: string[] };
/// ```
#[derive(Clone)]
struct ProfileLauncher {
    /// The program,
    /// with its full path.
    program: PathBuf,
    /// The arguments before the address.
    /// What:
    ///     `Vec<OsString>` is an owned list of owned texts.
    fixed_arguments: Vec<OsString>,
}

/// What:
///     Whether a registered name is one of the Firefox channels.
///     `&str` is text lent to read and `-> bool` answers yes or no.
/// Why:
///     Only these keep profiles this file can read the Firefox way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isFirefox(id: string): boolean;
/// ```
fn is_firefox(id: &str) -> bool {
    // What:     `matches!(value, a | b | c)` is true when the value is one of the listed ones.
    // Why:      A short fixed list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ['firefox.desktop', 'firefox-esr.desktop', 'firefox-developer-edition.desktop'].includes(id);
    // ```
    return matches!(
        id,
        "firefox.desktop" | "firefox-esr.desktop" | "firefox-developer-edition.desktop"
    );
}

/// What:
///     Splits a desktop entry's command line with one address field at its end into a program and fixed arguments.
///     `-> Option<ProfileLauncher>` is "a launcher or nothing".
/// Why:
///     Profile arguments can then be put where the address field stands,
///     while the desktop still handles every other kind of field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function profileLauncher(application: AppInfo): ProfileLauncher | undefined;
/// ```
fn profile_launcher(application: &gio::AppInfo) -> Option<ProfileLauncher> {
    // What:     `.commandline()?` takes the command line, or leaves with "nothing". `shell_parse_argv` splits it
    //           into arguments as a shell would; `.ok()?` leaves with "nothing" on a failure.
    // Why:      GLib reads the quoting already parsed from the desktop entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argv = shellParse(application.getCommandline()); if (argv === undefined) return undefined;
    // ```
    let mut arguments = gio::glib::shell_parse_argv(application.commandline()?).ok()?;
    // `.pop()` takes the last argument off the list.
    let address_field = arguments.pop()?;
    // `&&` is "and": neither of the two address fields, so no launcher.
    if address_field != "%u" && address_field != "%U" {
        // What:     `None` is the "nothing" case of `Option`.
        // Why:      This entry is opened by the desktop only.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What:     `.iter().any(|argument| ...)` asks whether one argument passes the test; `|argument| ...` is an
    //           arrow function. `.as_encoded_bytes()` views it as bytes and `b'%'` is the byte of the percent
    //           sign.
    // Why:      Other field codes need the desktop's own expansion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (argv.some((argument) => argument.includes('%'))) return undefined;
    // ```
    if arguments
        .iter()
        .any(|argument| return argument.as_encoded_bytes().contains(&b'%'))
    {
        return None;
    }
    // What:     `find_program_in_path` looks the first argument up as a shell looks up a command.
    // Why:      A profile's browser is started directly, which needs its full path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = which(argv[0]); if (program === undefined) return undefined;
    // ```
    let program = gio::glib::find_program_in_path(arguments.first()?)?;
    // `.split_off(1)` cuts the list after its first entry and hands over the rest.
    let fixed_arguments = arguments.split_off(1);
    // `Some(...)` is the "there is a value" case of `Option`.
    return Some(ProfileLauncher {
        program,
        fixed_arguments,
    });
}

/// What:
///     The two folders Firefox keeps its profile lists in.
///     `[PathBuf; 2]` is a list of exactly two paths,
///     the sibling of the growable `Vec<PathBuf>`.
/// Why:
///     Older Firefox lists can stay under the home folder after newer versions use the configuration folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firefoxFolders(): [string, string];
/// ```
pub(crate) fn firefox_folders() -> [PathBuf; 2] {
    // What:     `gio::glib::home_dir()` and `user_config_dir()` are GLib's answers for the two folders;
    //           `.join(...)` appends a path to each.
    // Why:      These are where Firefox keeps `profiles.ini`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [join(homedir(), '.mozilla/firefox'), join(configFolder(), 'mozilla/firefox')];
    // ```
    return [
        gio::glib::home_dir().join(".mozilla/firefox"),
        gio::glib::user_config_dir().join("mozilla/firefox"),
    ];
}

/// What:
///     The folder Helium keeps its profiles in,
///     following the variables Chromium follows.
/// Why:
///     The browser has to be given the same folder the profile list was read from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function heliumRoot(): string;
/// ```
pub(crate) fn helium_root() -> PathBuf {
    // What:     `if let Some(directory) = std::env::var_os(...) && !directory.is_empty()` runs the block only when
    //           the variable is set and not empty; `Some(...)` is "there is a value".
    // Why:      Chromium's first override names the whole folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.env.CHROME_USER_DATA_DIR) return process.env.CHROME_USER_DATA_DIR;
    // ```
    if let Some(directory) = std::env::var_os("CHROME_USER_DATA_DIR")
        && !directory.is_empty()
    {
        // `PathBuf::from` turns the text into a path.
        return PathBuf::from(directory);
    }
    // The second override names the configuration folder.
    if let Some(directory) = std::env::var_os("CHROME_CONFIG_HOME")
        && !directory.is_empty()
    {
        return PathBuf::from(directory).join("net.imput.helium");
    }
    return gio::glib::user_config_dir().join("net.imput.helium");
}

/// What:
///     The picker's rows,
///     sorted by their text without regard to capital letters.
///     `pub` offers it to the picker;
///     its name says nothing about this system.
/// Why:
///     Every request reads the registered browsers and their profiles again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function findChoices(): Choice[];
/// ```
pub fn find_choices() -> Vec<Choice> {
    return find_choices_following(&mut |_| {});
}

/// What:
///     The picker's rows,
///     telling `follow` of each folder before reading it.
/// Why:
///     The server's watcher must watch every folder it reads before a change in it could be missed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function findChoicesFollowing(follow: (folder: string) => void): Choice[];
/// ```
pub fn find_choices_following(
    follow: &mut dyn FnMut(&Path),
) -> Vec<Choice> {
    follow_browser_folders(follow);
    let browsers = registered_applications::web_browsers();

    // What:     `BTreeMap::new()` is an empty map; the loop walks `&browsers`, lending each entry as a name and an
    //           application. `if ... && let Some(launcher) = ... && ...` runs the block when all three hold and
    //           names the launcher. `.clone()` copies the name into the map.
    // Why:      Profile rows are made for Firefox installations with plain command lines only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [id, application] of browsers) { }
    // ```
    let mut firefox = BTreeMap::new();
    for (id, application) in &browsers {
        if is_firefox(id)
            && let Some(launcher) = profile_launcher(application.information())
            && launcher.fixed_arguments.is_empty()
        {
            firefox.insert(id.clone(), launcher);
        }
    }
    // `Vec::new()` is an empty list: with no Firefox there is nothing to read. `&firefox_folders()` lends the two.
    let found_firefox_profiles = if firefox.is_empty() {
        Vec::new()
    } else {
        profiles::firefox_profiles_in_following(&firefox_folders(), follow)
    };

    let mut choices = Vec::new();
    for (id, application) in browsers {
        let name = application.name();
        // `.get(&id)` looks the name up and answers the launcher or nothing.
        if let Some(launcher) = firefox.get(&id) {
            for profile in profiles::profiles_for_firefox(
                &found_firefox_profiles,
                &launcher.program,
                firefox.len() == 1,
            ) {
                // `format!` builds the row's text from the two names.
                let label = format!("{name} · {}", profile.name);
                choices.push(profile_choice(label, launcher.clone(), profile));
            }
        } else if id == "helium.desktop"
            && let Some(launcher) = profile_launcher(application.information())
        {
            for profile in profiles::helium_profiles_following(&helium_root(), follow) {
                let label = format!("{name} · {}", profile.name);
                choices.push(profile_choice(label, launcher.clone(), profile));
            }
        }
        // What:     `Opening::Application(application)` moves the application into the row.
        // Why:      Every browser also has a row of its own without a profile.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // choices.push({ label: name, opening: { kind: 'application', application } });
        // ```
        choices.push(Choice {
            label: name,
            opening: Opening::Application(application),
        });
    }
    // What:     `sort_by_cached_key` sorts by a text computed once for each row; `.to_lowercase()` computes it.
    // Why:      Rows stand in the order people expect.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // choices.sort((a, b) => a.label.toLowerCase().localeCompare(b.label.toLowerCase()));
    // ```
    choices.sort_by_cached_key(|choice| return choice.label.to_lowercase());
    return choices;
}

/// What:
///     Tells `follow` of every folder GIO reads the desktop's browsers from,
///     and of each folder directly inside an applications folder.
/// Why:
///     A desktop entry,
///     `mimeapps.list` or a browser's desktop entry is followed there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function followBrowserFolders(follow: (folder: string) => void): void;
/// ```
fn follow_browser_folders(follow: &mut dyn FnMut(&Path)) {
    follow(&gio::glib::user_config_dir());
    for folder in gio::glib::system_config_dirs() {
        follow(&folder);
    }
    let mut data_folders = vec![gio::glib::user_data_dir()];
    data_folders.extend(gio::glib::system_data_dirs());
    for data_folder in data_folders {
        let applications = data_folder.join("applications");
        follow(&applications);
        // GIO reads desktop entries below an applications folder too; watch each such folder.
        if let Ok(entries) = std::fs::read_dir(&applications) {
            for entry in entries.flatten() {
                if entry.path().is_dir() {
                    follow(&entry.path());
                }
            }
        }
    }
}

/// What:
///     The row of one profile.
///     The values are taken over,
///     so their parts move into the row.
/// Why:
///     Firefox and Helium rows are built the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function profileChoice(label: string, launcher: ProfileLauncher, profile: Profile): Choice;
/// ```
fn profile_choice(
    label: String,
    launcher: ProfileLauncher,
    profile: profiles::Profile,
) -> Choice {
    // `.extend(...)` appends the profile's arguments after the desktop entry's.
    let mut arguments = launcher.fixed_arguments;
    arguments.extend(profile.arguments);
    return Choice {
        label,
        opening: Opening::StartProgram {
            program: launcher.program,
            arguments,
            profile_folder: profile.directory,
        },
    };
}

/// The tests of this file stand beside it.
#[cfg(test)]
#[path = "browser_discovery_on_linux_tests.rs"]
mod browser_discovery_on_linux_tests;
