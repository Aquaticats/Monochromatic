#![allow(dead_code)]
//! What:
//! Finds the installed PowerShell 7 program for the hook tests.
//! Why:
//! The tests run a real pwsh and fail with the install step when it is missing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/finding-pwsh.ts
//! export function pwshBinary(): string;
//! ```

/// Import the file functions.
/// What:
/// `fs` asks whether a candidate is a file and reads its execute bits.
/// Why:
/// A folder named `pwsh` is not the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statSync } from 'node:fs';
/// ```
use std::fs;

/// Import the Unix permission bits.
/// What:
/// `PermissionsExt` checks that the candidate has an execute bit.
/// Why:
/// Only an executable file can start the shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;

/// Import the path types.
/// What:
/// `Path` borrows a path and `PathBuf` owns one.
/// Why:
/// The search returns an owned path to the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// Finds the installed PowerShell 7 program.
/// Why:
/// The hook tests run a real pwsh and must fail with the install step when it is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pwshBinary(): string { ...
/// }
/// ```
pub fn pwsh_binary() -> PathBuf {
    let mut folders: Vec<PathBuf> = Vec::new();
    if let Some(path_value) = std::env::var_os("PATH") {
        folders.extend(std::env::split_paths(&path_value));
    }
    // `CARGO_MANIFEST_DIR` is `package/secret-store/cli`; three folders up is the checkout root.
    if let Some(checkout_root) = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(3) {
        folders.push(checkout_root.join(".cache").join("chromapm-bin"));
    }
    for directory in folders {
        let candidate: PathBuf = directory.join("pwsh");
        if let Ok(metadata) = fs::metadata(&candidate)
            && metadata.is_file()
            && (metadata.permissions().mode() & 0o111) != 0
        {
            return candidate;
        }
    }
    panic!(
        "pwsh is not installed: it is on neither PATH nor this checkout's .cache/chromapm-bin; install it with `pants --no-pantsd run //:chromapm.install` in the repository root"
    );
}
