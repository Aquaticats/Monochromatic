//! What:
//! A folder of the person for files that are needed only for a moment.
//! Why:
//! The common folder for such files is open to everyone,
//! and on some computers it is small or on another disk.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const aPlaceForAMoment = () => process.env.XDG_RUNTIME_DIR ?? join(homedir(), '.cache');
//! ```

/// What:
/// The environment and folders.
/// Why:
/// The folder of a session is named in a variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync } from 'node:fs';
/// ```
use std::{
    env,
    fs,
};

/// What:
/// The type for a path that owns its text.
/// Why:
/// The caller puts the name of a file behind it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::PathBuf;

/// What:
/// The folder of the session,
/// which only the person can open and which is emptied when they sign out.
/// Without a session it is a folder in their home.
/// Why:
/// Programs that are started at a certain time or from another computer often have no session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aPlaceForAMoment = () => process.env.XDG_RUNTIME_DIR ?? join(homedir(), '.cache');
/// ```
pub fn a_place_for_a_moment() -> Result<PathBuf, String> {
    if let Some(folder) = env::var_os("XDG_RUNTIME_DIR") {
        let path: PathBuf = PathBuf::from(folder);
        if path.is_dir() {
            return Ok(path);
        }
    }
    let Some(home) = env::var_os("HOME") else {
        return Err(String::from(
            "neither XDG_RUNTIME_DIR nor HOME is set, so there is no place for a temporary file",
        ));
    };
    let path: PathBuf = PathBuf::from(home).join(".cache");
    return match fs::create_dir_all(&path) {
        Ok(()) => Ok(path),
        Err(problem) => Err(format!("{} cannot be made: {problem}", path.display())),
    };
}
