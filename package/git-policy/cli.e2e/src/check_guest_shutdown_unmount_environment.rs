//! What:
//!  The environment a shutdown-unmount driver gives each child it starts,
//!  including the `CHECK_HOME` folder a check hands it.
//! Why:
//!  The TypeScript driver reads `CHECK_HOME` in
//!  `package/git-policy/cli/bin/the-home-a-check-gives-its-children-for-tests.ts`
//!  and hands its `mvm`,
//!  `node` and `tar` children that folder's home and XDG paths.
//!  The shared container-tests crate has no Rust port of that module yet,
//!  so this module is the typed integration point that binds the same rule to
//!  the shared `SupervisorProgramRunner::with_environment` child environment.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const given = await environmentAGuestDriversChildIsGiven();
//! // given.kind === 'this-run-named-a-home' ? given.variables : process.env
//! ```

/// Import `SupervisorProgramRunner`.
/// What:
///     `SupervisorProgramRunner` is the shared program runner that starts
///     children through the accepted supervisor and can replace the child's
///     whole environment when given one.
/// Why:
///     The driver's production children must run through the shared runner,
///     and a named `CHECK_HOME` changes the environment they receive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SupervisorProgramRunner } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;

/// Import the shared owner-only folder mode.
/// What:
///     `FOLDER_MODE` is `0o700`,
/// the mode a check gives its runtime folder.
/// Why:
///     `XDG_RUNTIME_DIR` must belong to the account alone,
///     and the TS helper chmods that folder to `0o700`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FOLDER_MODE } from '../bin/mvm-guest-bounds.ts';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::FOLDER_MODE;

/// Import the shared POSIX path join.
/// What:
///     `join_posix` joins path pieces with Node's POSIX rules,
///     resolving `.` and `..` the way Node's `path.join` does.
/// Why:
///     The check-home child paths are handed to child processes as strings
///     and must match the TypeScript helper's `join(folder, 'home')` text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;

/// Import the owned map type.
/// What:
///     `BTreeMap` holds one entry per environment variable name in sorted
///     order;
/// its siblings would be `HashMap` (unordered) or a `Vec` of pairs
///     (which could hold duplicate names).
/// Why:
///     Building the child environment from a map gives one value per name
///     and a deterministic order before handing it to the runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const variables: Record<string, string> = {};
/// ```
use std::collections::BTreeMap;

/// Import filesystem creation and permission calls.
/// What:
///     `create_dir_all` makes each missing check-home folder,
///     `set_permissions` states the runtime folder's owner-only mode,
///     and `Permissions::from_mode` builds that mode value.
/// Why:
///     A named `CHECK_HOME` makes its home and XDG folders before the child
///     starts,
/// exactly as the TypeScript helper does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(path, { recursive: true });
/// await chmod(runtime, 0o700);
/// ```
use std::fs::{
    Permissions,
    create_dir_all,
    set_permissions,
};

/// Import the Unix permission mode constructor.
/// What:
///     `PermissionsExt::from_mode` turns the numeric mode bits into the
///     `Permissions` value `set_permissions` takes.
/// Why:
///     The runtime folder's mode is set explicitly rather than inherited from
///     the process umask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { mode: 0o700 }
/// ```
use std::os::unix::fs::PermissionsExt;

/// What:
///  The variable a run uses to name the folder a check's children receive as their home.
/// Why:
///  Both the TypeScript helper and every check of this package read this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_HOME_A_CHECK_GIVES_ITS_CHILDREN_VARIABLE = 'CHECK_HOME';
/// ```
pub const THE_HOME_A_CHECK_GIVES_ITS_CHILDREN_VARIABLE: &str = "CHECK_HOME";

/// What:
///  The variables that name this account's session bus and runtime folder.
/// Why:
///  A fixture child is never handed the account's session places,
///  matching `environmentAFixtureChildMayInherit` in the TypeScript helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sessionPlaceNames = ['DBUS_SESSION_BUS_ADDRESS', 'XDG_RUNTIME_DIR'];
/// ```
const SESSION_PLACE_NAMES: [&str; 2] = ["DBUS_SESSION_BUS_ADDRESS", "XDG_RUNTIME_DIR"];

/// What:
///  Join one folder text and one child name with the shared POSIX join rule.
/// Why:
///  Every named `CHECK_HOME` child path is built with Node's `path.join`,
///  which normalizes separators and parent components.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(folder, child);
/// ```
fn check_home_child_path(
    folder: &str,
    child: &str,
) -> String {
    return join_posix(&[folder.to_owned(), child.to_owned()]);
}

/// What:
///  Make every folder the named check home holds and answer its child environment.
/// Why:
///  The driver's children write their stores and caches under this folder
///  rather than the account's own home,
///  and the captured fixture pins the exact variables and paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function theHomeACheckGivesItsChildren({ name }) {
///   const folder = process.env.CHECK_HOME;
///   const home = join(folder, 'home');
///   const runtime = join(folder, 'runtime');
///   const temporary = join(folder, 'tmp');
///   await Promise.all([home, runtime, temporary, join(folder, 'cache'), join(folder, 'config'), join(folder, 'data'), join(folder, 'state')].map((each) => mkdir(each, { recursive: true })));
///   await chmod(runtime, 0o700);
///   return { folder, home, runtime, temporary };
/// }
/// ```
fn named_check_home_variables(
    folder: &str,
    inherited: &[(String, String)],
) -> Result<Vec<(String, String)>, std::io::Error> {
    // Build the seven folder paths the check home owns.
    let home: String = check_home_child_path(folder, "home");
    let runtime: String = check_home_child_path(folder, "runtime");
    let temporary: String = check_home_child_path(folder, "tmp");
    let cache: String = check_home_child_path(folder, "cache");
    let config: String = check_home_child_path(folder, "config");
    let data: String = check_home_child_path(folder, "data");
    let state: String = check_home_child_path(folder, "state");
    // Make every folder recursively before any child starts.
    let folders: [&String; 7] = [&home, &runtime, &temporary, &cache, &config, &data, &state];
    for each_folder in folders {
        create_dir_all(each_folder.as_str())?;
    }
    // State the runtime folder's owner-only mode explicitly.
    set_permissions(runtime.as_str(), Permissions::from_mode(FOLDER_MODE))?;
    // Start from the inherited variables without the account's session places.
    let mut variables: BTreeMap<String, String> = BTreeMap::new();
    for (name, value) in inherited {
        if SESSION_PLACE_NAMES.contains(&name.as_str()) {
            continue;
        }
        variables.insert(name.clone(), value.clone());
    }
    // Overwrite the check folders and pass CHECK_HOME on to the child.
    variables.insert(String::from("HOME"), home);
    variables.insert(String::from("TMPDIR"), temporary.clone());
    variables.insert(String::from("TMP"), temporary);
    variables.insert(String::from("XDG_CACHE_HOME"), cache);
    variables.insert(String::from("XDG_CONFIG_HOME"), config);
    variables.insert(String::from("XDG_DATA_HOME"), data);
    variables.insert(String::from("XDG_RUNTIME_DIR"), runtime);
    variables.insert(String::from("XDG_STATE_HOME"), state);
    variables.insert(
        String::from(THE_HOME_A_CHECK_GIVES_ITS_CHILDREN_VARIABLE),
        folder.to_owned(),
    );
    return Ok(variables.into_iter().collect());
}

/// What:
///  Build the production runner for a driver whose process environment is given.
/// Why:
///  A named non-empty `CHECK_HOME` makes its folders and gives every child the
///  check home's variables with the account's session places removed;
///  without one the runner receives the same inherited variables unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const given = await environmentAGuestDriversChildIsGiven();
/// const runner = given.kind === 'this-run-named-a-home'
///   ? new SupervisorProgramRunner({ environment: given.variables })
///   : new SupervisorProgramRunner();
/// ```
pub fn supervisor_runner_from_environment(
    inherited: &[(String, String)]
) -> Result<SupervisorProgramRunner, std::io::Error> {
    // Find the first CHECK_HOME value in the inherited environment.
    let named_check_home: Option<&str> = inherited
        .iter()
        .find(|(name, _value)| return name == THE_HOME_A_CHECK_GIVES_ITS_CHILDREN_VARIABLE)
        .map(|(_name, value)| return value.as_str());
    return match named_check_home {
        // An absent or empty variable leaves every inherited variable standing.
        None => Ok(SupervisorProgramRunner::with_environment(
            inherited.to_vec(),
        )),
        Some(folder) if folder.is_empty() => Ok(SupervisorProgramRunner::with_environment(
            inherited.to_vec(),
        )),
        // A named folder gets its folders made and its variables handed to every child.
        Some(folder) => {
            let variables: Vec<(String, String)> = named_check_home_variables(folder, inherited)?;
            return Ok(SupervisorProgramRunner::with_environment(variables));
        }
    };
}
