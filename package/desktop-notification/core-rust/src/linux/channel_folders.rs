//! Where the channels of the person who runs the program are kept,
//! Linux only.

/// The variables of the process.
/// What:
///     `std::env` is the standard library's view of what the process was started with.
///     `var_os` reads one variable and gives nothing when it is not set,
///     and `split_paths` cuts a list of folders at its `:`.
/// Why:
///     `HOME` and the XDG variables say where this person's files are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `process.env`, and `value.split(path.delimiter)`.
/// ```
use std::env;
/// An owned path.
/// What:
///     `PathBuf` is a path this value owns (its sibling `&Path` only borrows one).
/// Why:
///     The folders outlive the function that reads the variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A string; `node:path` has no type of its own for a path.
/// ```
use std::path::PathBuf;
/// A length of time.
/// What:
///     `Duration` is a span of time with its unit built in.
/// Why:
///     The creation of a channel has a longest wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A number of milliseconds.
/// ```
use std::time::Duration;

/// Imports the longest one step on the bus may take.
use crate::linux::dbus_step_bound::DBUS_STEP_BOUND;

/// The longest the creation of one channel waits for anybody else,
/// all the waits together:
/// the notification server's answer to who it is,
/// another writer of `plasmanotifyrc`
/// that holds KConfig's lock,
/// and the sending of the signal.
///
/// It is the bound of one step on the bus,
/// whose measurement is at [`DBUS_STEP_BOUND`].
/// The crate's own reading,
/// writing and renaming of the two files is not under it:
/// on this computer at a load average of 121,
/// on the ZFS home folder,
/// creating,
/// writing and renaming a file took 2.2 to 5.8 ms in thirty tries
/// (2026-12-25).
pub const CHANNEL_CREATION_BOUND: Duration = DBUS_STEP_BOUND;

/// What:
///     `ChannelFolders` holds the folders a channel depends on and how long its creation waits.
///     `#[derive(Clone, Debug)]` writes the code that copies and prints the value.
///     `Vec<PathBuf>` is a growable list of paths.
/// Why:
///     A test gives folders of its own,
///     so nothing it does touches the person's files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ChannelFolders = { data: string; config: string; systemConfigs: string[]; longestWaitMs: number };
/// ```
#[derive(Clone, Debug)]
pub struct ChannelFolders {
    /// The data folder (`XDG_DATA_HOME`),
    /// which holds `knotifications6`.
    pub data: PathBuf,
    /// The config folder (`XDG_CONFIG_HOME`),
    /// which holds the person's `plasmanotifyrc`.
    pub config: PathBuf,
    /// The system's config folders (`XDG_CONFIG_DIRS`),
    /// whose `plasmanotifyrc` gives defaults.
    pub system_configs: Vec<PathBuf>,
    /// The longest the creation of a channel waits,
    /// [`CHANNEL_CREATION_BOUND`] outside tests.
    pub longest_wait: Duration,
}

/// Methods of `ChannelFolders`.
impl ChannelFolders {
    /// What:
    ///     `of_this_person` reads the folders from the variables of the process.
    ///     `Option<ChannelFolders>` is "the folders or nothing".
    /// Why:
    ///     A process without `HOME` has no person to keep channels for.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function ofThisPerson(): ChannelFolders | undefined
    /// ```
    pub fn of_this_person() -> Option<ChannelFolders> {
        // What:     `?` leaves the function with `None` when there is no value.
        // Why:      The person's two folders are under the home folder unless a variable says otherwise.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const home = absoluteFolder('HOME'); if (home === undefined) return undefined;
        // ```
        let home: PathBuf = absolute_folder("HOME")?;
        // What:     `match` takes the value, or gives another for "nothing"; `.join(..)` appends to a path.
        // Why:      The XDG specification gives these as the folders when the variable is not set.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const data = absoluteFolder('XDG_DATA_HOME') ?? join(home, '.local/share');
        // ```
        let data: PathBuf = match absolute_folder("XDG_DATA_HOME") {
            Some(folder) => folder,
            None => home.join(".local/share"),
        };
        let config: PathBuf = match absolute_folder("XDG_CONFIG_HOME") {
            Some(folder) => folder,
            None => home.join(".config"),
        };
        // What:     `env::split_paths` walks the folders of the list; `Vec::new()` is an empty list and
        //           `.push` adds to it. `&value` lends the text to be cut.
        // Why:      Plasma reads defaults from these, among them the folder of its look-and-feel's defaults.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const listed = (process.env.XDG_CONFIG_DIRS ?? '').split(':').filter(isAbsolute);
        // ```
        let mut listed: Vec<PathBuf> = Vec::new();
        if let Some(value) = env::var_os("XDG_CONFIG_DIRS") {
            for folder in env::split_paths(&value) {
                if folder.is_absolute() {
                    listed.push(folder);
                }
            }
        }
        // What:     `if` is a value here. `vec![..]` is a list written out.
        // Why:      The specification's default when the variable names no folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const systemConfigs = listed.length === 0 ? ['/etc/xdg'] : listed;
        // ```
        let system_configs: Vec<PathBuf> = if listed.is_empty() {
            vec![PathBuf::from("/etc/xdg")]
        } else {
            listed
        };
        // `Some(..)` marks the value as present.
        return Some(ChannelFolders {
            data,
            config,
            system_configs,
            longest_wait: CHANNEL_CREATION_BOUND,
        });
    }
}

/// What:
///     The folder the variable `name` holds,
///     when it holds an absolute path.
///     `&str` is a borrowed text.
/// Why:
///     The XDG specification says a relative path in these variables is to be ignored,
///     and an empty one is relative.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const absoluteFolder = (name: string): string | undefined => isAbsolute(process.env[name] ?? '') ? process.env[name] : undefined;
/// ```
fn absolute_folder(name: &str) -> Option<PathBuf> {
    // What:     `?` leaves with "nothing" when the variable is not set, and `Some(..)` marks a value
    //           as present. `PathBuf::from` makes a path of the text.
    // Why:      As the comment above says.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value !== undefined && isAbsolute(value) ? value : undefined;
    // ```
    let folder = PathBuf::from(env::var_os(name)?);
    if !folder.is_absolute() {
        return None;
    }
    return Some(folder);
}
