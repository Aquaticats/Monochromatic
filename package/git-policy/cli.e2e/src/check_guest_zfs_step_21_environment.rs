//! The environment a guest driver gives each child it starts.
//! Why:
//!  The TypeScript helper reads `CHECK_HOME`,
//!  makes the child's own home,
//!  runtime,
//!  temporary and XDG folders,
//!  removes this session's runtime directory and bus address,
//!  and otherwise leaves the inherited variables standing.
//!  This module ports that rule without changing process-wide state.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { environmentAGuestDriversChildIsGiven } from './the-home-a-check-gives-its-children-for-tests.ts';
//! ```

/// Import `BTreeMap` for the variables ordered by name.
/// What:
///  `BTreeMap` is the standard sorted map (sibling `HashMap` has no stable order).
/// Why:
///  Tests and child setup compare one deterministic variable map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const variables: Record<string, string> = {};
/// ```
use std::collections::BTreeMap;

/// Import filesystem creation,
/// permissions and path joining.
/// What:
///  `create_dir_all` makes the nested folders (sibling `create_dir` fails on absent parents);
///  `set_permissions` applies the owner-only runtime mode;
///  `Path` and `PathBuf` hold the folder paths.
/// Why:
///  The helper creates the check's folder tree before any child starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmod, mkdir } from 'node:fs/promises';
/// import { join } from 'node:path';
/// ```
use std::fs::{
    create_dir_all,
    set_permissions,
};
use std::os::unix::fs::PermissionsExt;
use std::path::{
    PathBuf,
};

/// Import the shared POSIX path joiner.
/// What:
///  `join_posix` formats joined paths the way `node:path` `join` does (sibling `Path::join` keeps `..`).
/// Why:
///  The captured environment variables use POSIX joined paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(folder, 'runtime');
/// ```
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;

/// The variable that names the folder a check's children write under.
/// What:
///  `CHECK_HOME_VARIABLE` is the environment name (sibling `String` would allocate).
/// Why:
///  A run that sets it hands its children one disposable home tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_HOME_A_CHECK_GIVES_ITS_CHILDREN_VARIABLE = 'CHECK_HOME';
/// ```
pub const CHECK_HOME_VARIABLE: &str = "CHECK_HOME";

/// The session bus variable no child inherits.
/// What:
///  `DBUS_SESSION_BUS_ADDRESS` is the environment name (sibling `String` would allocate).
/// Why:
///  A fixture child must not reach the account's session bus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DBUS_SESSION_BUS_ADDRESS = 'DBUS_SESSION_BUS_ADDRESS';
/// ```
const DBUS_SESSION_BUS_ADDRESS: &str = "DBUS_SESSION_BUS_ADDRESS";

/// The session runtime variable replaced when a check home is named.
/// What:
///  `XDG_RUNTIME_DIR_VARIABLE` is the environment name (sibling `String` would allocate).
/// Why:
///  An inherited runtime directory would name the account's services.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const XDG_RUNTIME_DIR = 'XDG_RUNTIME_DIR';
/// ```
const XDG_RUNTIME_DIR_VARIABLE: &str = "XDG_RUNTIME_DIR";

/// The permission mode of the child's runtime folder.
/// What:
///  `RUNTIME_MODE` is 0700 (sibling `i32` would need a cast for the permissions API).
/// Why:
///  A program that keeps a socket refuses a runtime folder another account may read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chmod(runtime, 0o700);
/// ```
const RUNTIME_MODE: u32 = 0o700;

/// The seven folders made below `CHECK_HOME`.
/// What:
///  `FOLDER_NAMES` lists the fixed names (sibling `Vec` would allocate).
/// Why:
///  One loop creates the home,
/// runtime,
/// temporary,
/// cache,
/// config,
/// data and state folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ['home', 'runtime', 'tmp', 'cache', 'config', 'data', 'state'];
/// ```
const FOLDER_NAMES: [&str; 7] = [
    "home",
    "runtime",
    "tmp",
    "cache",
    "config",
    "data",
    "state",
];

/// The environment a guest driver gives each child.
/// What:
///  `guest_child_environment` returns `None` when no check home is named,
///  or the complete variable list when one is,
///  and creates the folder tree below it.
///  `check_home` and the inherited pairs are borrowed;
///  the returned pairs own their names and values (sibling `&str` would borrow the caller slice).
/// Why:
///  A real run inherits this process's environment,
///  while a check run keeps its child's home and XDG places inside a disposable folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function environmentAGuestDriversChildIsGiven(): Promise<
///   { kind: 'this-run-named-a-home'; variables: NodeJS.ProcessEnv } |
///   { kind: 'this-run-named-none' }
/// >;
/// ```
pub fn guest_child_environment(
    check_home: Option<&str>,
    inherited: &[(String, String)],
) -> std::io::Result<Option<Vec<(String, String)>>> {
    // Choose the named folder, treating absence or empty text as no check home.
    // Why: The TypeScript helper reads an absent or empty CHECK_HOME as a real run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = process.env[CHECK_HOME];
    // if (named === undefined || named === '') return { kind: 'this-run-named-none' };
    // ```
    let folder_text: &str = match check_home {
        // A non-empty word names the disposable home folder.
        // Why: The child's folders all live below it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return named;
        // ```
        Some(named) if !named.is_empty() => named,
        // Absence or empty text leaves the process environment standing.
        // Why: A real driver changes no child environment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'this-run-named-none' };
        // ```
        _ => return Ok(None),
    };
    // Borrow the named folder as a path without taking ownership.
    // Why: Every child folder joins below this one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = named;
    // ```
    // Create the seven folders under it.
    // Why: A child program writes its home, sockets and temporary files only inside them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await Promise.all(FOLDER_NAMES.map((name) => mkdir(join(folder, name), { recursive: true })));
    // ```
    for name in FOLDER_NAMES {
        // Build one child folder path as an owned value.
        // Why: `create_dir_all` needs a path that lives through the call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const each = join(folder, name);
        // ```
        let each: PathBuf = join_posix(&[folder_text.to_owned(), name.to_owned()]).into();
        // Create the folder and any missing parent.
        // Why: The child's parent folders may not exist before the first run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await mkdir(each, { recursive: true });
        // ```
        create_dir_all(each.as_path())?;
    }
    // Build the runtime folder path for its owner-only mode.
    // Why: The runtime folder must belong to this account alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runtime = join(folder, 'runtime');
    // ```
    let runtime: PathBuf = join_posix(&[folder_text.to_owned(), String::from("runtime")]).into();
    // Tighten the runtime folder to owner-only permissions.
    // Why: Another account must not read the child's sockets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await chmod(runtime, 0o700);
    // ```
    set_permissions(runtime.as_path(), std::fs::Permissions::from_mode(RUNTIME_MODE))?;
    // Start the child variable map from the inherited environment minus session places.
    // Why: The fixture child keeps ordinary variables and loses this session's bus and runtime.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const variables: NodeJS.ProcessEnv = { ...environmentAFixtureChildMayInherit() };
    // ```
    let mut variables: BTreeMap<String, String> = BTreeMap::new();
    for (name, value) in inherited {
        // Skip either session place.
        // Why: The child gets its own runtime folder and no bus address.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (sessionPlaceNames.includes(name)) continue;
        // ```
        if name == DBUS_SESSION_BUS_ADDRESS || name == XDG_RUNTIME_DIR_VARIABLE {
            continue;
        }
        // Copy the allowed inherited variable.
        // Why: Ordinary settings such as PATH and LANG stay.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // variables[name] = value;
        // ```
        variables.insert(name.clone(), value.clone());
    }
    // Insert one joined child variable.
    // Why: The map owns each name and value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // variables[name] = joined;
    // ```
    let mut set_variable = |name: &str, joined: String| {
        // Store the joined value under its environment name.
        // Why: Every variable is emitted from this one map.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // variables[name] = joined;
        // ```
        variables.insert(name.to_owned(), joined);
    };
    // Set the check home itself for a nested check.
    // Why: The TypeScript environment repeats this variable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // variables[CHECK_HOME] = folder;
    // ```
    set_variable(CHECK_HOME_VARIABLE, folder_text.to_owned());
    // Set the home folder.
    // Why: A local `mvm create` stores its machines under HOME.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // variables.HOME = join(folder, 'home');
    // ```
    set_variable("HOME", join_posix(&[folder_text.to_owned(), String::from("home")]));
    // Set the temporary folder names.
    // Why: Node and helper programs use either TMPDIR or TMP.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // variables.TMPDIR = variables.TMP = join(folder, 'tmp');
    // ```
    let temporary: String = join_posix(&[folder_text.to_owned(), String::from("tmp")]);
    set_variable("TMPDIR", temporary.clone());
    set_variable("TMP", temporary);
    // Set the four XDG folders inside the check home.
    // Why: Cache, config, data and state must not reach the account's own folders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // variables.XDG_RUNTIME_DIR = join(folder, 'runtime');
    // variables.XDG_CACHE_HOME = join(folder, 'cache');
    // variables.XDG_CONFIG_HOME = join(folder, 'config');
    // variables.XDG_DATA_HOME = join(folder, 'data');
    // variables.XDG_STATE_HOME = join(folder, 'state');
    // ```
    set_variable("XDG_RUNTIME_DIR", runtime.to_string_lossy().into_owned());
    set_variable("XDG_CACHE_HOME", join_posix(&[folder_text.to_owned(), String::from("cache")]));
    set_variable("XDG_CONFIG_HOME", join_posix(&[folder_text.to_owned(), String::from("config")]));
    set_variable("XDG_DATA_HOME", join_posix(&[folder_text.to_owned(), String::from("data")]));
    set_variable("XDG_STATE_HOME", join_posix(&[folder_text.to_owned(), String::from("state")]));
    // Collect the sorted map into an owned pair list.
    // Why: The supervisor takes a complete list of variables.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'this-run-named-a-home', variables };
    // ```
    return Ok(Some(variables.into_iter().collect()));
}
