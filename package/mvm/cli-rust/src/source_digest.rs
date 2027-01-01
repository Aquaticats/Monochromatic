//! What:
//!     Computes one digest over the Rust source files that decide what the `mvm` binary answers.
//! Why:
//!     The build embeds the digest at compile time and each run compares it with the source in the
//!     checkout it was started from,
//!     so a worktree's changed Rust source never gets an old answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // source-digest.ts: export function digestOfCheckout(root: string): string
//! ```

/// Import the digest that names the source tree.
/// What:
///     `Sha256` is a stateful digest and `Digest` gives `new`,
/// `update` and `finalize`.
///     Their sibling is `sha1`,
/// which is weaker and not in this crate's dependencies.
/// Why:
///     Both the build script and the program hash the same files with the same algorithm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use sha2::{
    Digest,
    Sha256,
};

/// Import the filesystem calls and path types.
/// What:
///     `fs::read` reads a file's bytes,
/// `fs::read_dir` lists a folder,
/// and `Path` and `PathBuf`
///     name a borrowed and an owned path.
///     Their siblings are `fs::read_to_string` and `String`,
/// which cannot hold arbitrary path bytes or binary files.
/// Why:
///     The digest walks the source folders,
/// sorts their files and hashes each file's bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, readdirSync } from 'node:fs';
/// import { join } from 'node:path';
/// ```
use std::{
    fs,
    path::{
        Path,
        PathBuf,
    },
};

/// Source folders under the checkout root whose `.rs` files are hashed.
/// What:
///     Each entry is this crate's `src` folder or the `src` folder of one local path dependency.
///     Their siblings are the manifest files in {@link SOURCE_FILES},
/// which are hashed beside them.
/// Why:
///     A change in this crate or one of its local dependencies makes the built binary answer from old code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SOURCE_FOLDERS = ['package/mvm/cli-rust/src', ...];
/// ```
pub(crate) const SOURCE_FOLDERS: &[&str] = &[
    "package/javascript-text/core-rust/src",
    "package/jsonc-edit/core-rust/src",
    "package/machine-traces-in-text/core-rust/src",
    "package/mvm/cli-rust/src",
    "package/quoting-a-word-for-every-shell/core-rust/src",
    "package/starting-and-watching-programs/core-rust/src",
];

/// Manifests and lock file under the checkout root that are hashed with the source folders.
/// What:
///     Each entry is the crate manifest,
/// its lock file,
/// or one local dependency's manifest.
///     Their siblings are the `.rs` files under {@link SOURCE_FOLDERS}.
/// Why:
///     A changed dependency,
/// feature or locked version also changes the program a build produces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SOURCE_FILES = ['package/mvm/cli-rust/Cargo.toml', ...];
/// ```
pub(crate) const SOURCE_FILES: &[&str] = &[
    "package/javascript-text/core-rust/Cargo.toml",
    "package/jsonc-edit/core-rust/Cargo.toml",
    "package/machine-traces-in-text/core-rust/Cargo.toml",
    "package/mvm/cli-rust/Cargo.lock",
    "package/mvm/cli-rust/Cargo.toml",
    "package/mvm/cli-rust/build.rs",
    "package/quoting-a-word-for-every-shell/core-rust/Cargo.toml",
    "package/starting-and-watching-programs/core-rust/Cargo.toml",
];

/// Lowercase hexadecimal digest of one checkout's Rust source.
/// What:
///     `pub(crate) fn digest_of_checkout(root) -> Result<String, String>` lists the files in
///     {@link SOURCE_FILES} and {@link SOURCE_FOLDERS}, sorts them, and hashes each relative path and its bytes.
///     Its sibling is a digest of only one file, which misses changes to the others.
/// Why:
///     The build bakes this text in and each run compares it with the checkout the caller stands in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function digestOfCheckout(root: string): string {
///   const hash = createHash('sha256');
///   for (const path of pathsSorted(root)) hash.update(path).update('\0').update(readFileSync(join(root, path))).update('\0');
///   return hash.digest('hex');
/// }
/// ```
pub(crate) fn digest_of_checkout(root: &Path) -> Result<String, String> {
    // What: every file path that belongs to the digest, filled by the lists and the folder walk.
    // Why:  one sorted list keeps the hash independent of filesystem order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths: string[] = [];
    // ```
    let mut paths: Vec<PathBuf> = Vec::new();
    // What: add every manifest and lock file named in the fixed list.
    // Why:  these files may change without adding a `.rs` file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const relative of SOURCE_FILES) paths.push(join(root, relative));
    // ```
    for relative in SOURCE_FILES {
        paths.push(root.join(*relative));
    }
    // What: add every file under each source folder.
    // Why:  a new or changed `.rs` file changes what the program answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const relative of SOURCE_FOLDERS) filesUnder(join(root, relative), paths);
    // ```
    for relative in SOURCE_FOLDERS {
        files_under(root.join(*relative).as_path(), &mut paths)?;
    }
    // What: put the paths in one stable order before hashing.
    // Why:  readdir order differs between filesystems and would change the digest without a source change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // paths.sort();
    // ```
    paths.sort();
    // What: the running SHA-256 digest whose last bytes are the answer.
    // Why:  both build and run compute the same value from the same files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hash = createHash('sha256');
    // ```
    let mut digest = Sha256::new();
    // What: read and hash each file's relative path and bytes.
    // Why:  the path is hashed too so renaming a file changes the digest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const path of paths) { ... }
    // ```
    for path in paths {
        // What: the file's path relative to the checkout root.
        // Why:  the same source under another root must produce the same digest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const relative = path.slice(root.length + 1);
        // ```
        let relative: &Path = path.strip_prefix(root).map_err(|error| {
            return format!(
                "mvm: cannot name {} relative to {}: {error}",
                path.display(),
                root.display()
            );
        })?;
        // What: the relative path as bytes for the digest.
        // Why:  a path is text the digest can include.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = relative.toString();
        // ```
        let name = relative.to_string_lossy();
        digest.update(name.as_bytes());
        digest.update([0u8]);
        // What: the file's whole contents.
        // Why:  only its bytes show whether this checkout's source matches the build's source.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bytes = readFileSync(path);
        // ```
        let bytes: Vec<u8> = fs::read(path.as_path()).map_err(|error| {
            return format!(
                "mvm: cannot read {} for its source digest: {error}",
                path.display()
            );
        })?;
        digest.update(bytes);
        digest.update([0u8]);
    }
    // What: the digest's bytes.
    // Why:  the next loop spells them as hexadecimal text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = hash.digest();
    // ```
    let bytes = digest.finalize();
    // What: the hexadecimal text built from the digest's bytes.
    // Why:  both programs compare text values baked into and computed by the binary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let hex = '';
    // ```
    let mut hex: String = String::with_capacity(bytes.len() * 2);
    // What: turn each byte into two lowercase hexadecimal digits.
    // Why:  that is the spelling Node's `digest('hex')` uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const byte of bytes) hex += byte.toString(16).padStart(2, '0');
    // ```
    for byte in bytes.iter() {
        hex.push_str(format!("{byte:02x}").as_str());
    }
    // What: hand the hex text back to the caller.
    // Why:  the build and run compare this text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return hex;
    // ```
    return Ok(hex);
}

/// Add every file below one folder,
/// without following symbolic links.
/// What:
///     `fn files_under(folder, found) -> Result<(), String>` walks folders with a work stack,
///     pushes subfolder paths onto the stack and file paths onto `found`.
///     Its sibling is `fs::read_dir` alone,
/// which lists only one level.
/// Why:
///     Each source folder holds files in subfolders,
/// and the digest needs all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function filesUnder(folder: string, found: string[]): void {
///   const pending = [folder];
///   while (pending.length > 0) for (const entry of readdirSync(pending.pop(), { withFileTypes: true })) { ... }
/// }
/// ```
fn files_under(
    folder: &Path,
    found: &mut Vec<PathBuf>,
) -> Result<(), String> {
    // What: the folders still to list, starting with the requested folder.
    // Why:  a stack walks subfolders without calling this function again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pending = [folder];
    // ```
    let mut pending: Vec<PathBuf> = vec![folder.to_path_buf()];
    // What: keep listing until no folder remains.
    // Why:  every folder below the starting folder must be visited.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (pending.length > 0) { ... }
    // ```
    while let Some(current) = pending.pop() {
        // What: the entries directly inside this folder.
        // Why:  each entry is either a file to hash or a subfolder to list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entries = readdirSync(current, { withFileTypes: true });
        // ```
        let entries = fs::read_dir(current.as_path()).map_err(|error| {
            return format!(
                "mvm: cannot list {} for its source digest: {error}",
                current.display()
            );
        })?;
        // What: visit every entry in this folder.
        // Why:  files go into the digest and subfolders onto the work stack.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const entry of entries) { ... }
        // ```
        for entry in entries {
            // What: one directory entry or the operating system's refusal to read it.
            // Why:  an unreadable entry must make the digest fail rather than silently differ.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const item = entryOrThrow();
            // ```
            let item = entry.map_err(|error| {
                return format!(
                    "mvm: cannot read an entry of {} for its source digest: {error}",
                    current.display()
                );
            })?;
            // What: the entry's full path.
            // Why:  `fs::read` and the digest need the path from the checkout root.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const path = join(current, item.name());
            // ```
            let path: PathBuf = item.path();
            // What: whether this entry is a folder.
            // Why:  subfolders are listed later and files are hashed now.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (item.isDirectory()) pending.push(path);
            // ```
            if path.is_dir() {
                pending.push(path);
            }
            // What: whether this entry is a regular file.
            // Why:  only regular files belong in the digest.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // else if (item.isFile()) found.push(path);
            // ```
            else if path.is_file() {
                found.push(path);
            }
        }
    }
    // What: report success after every listed folder was visited.
    // Why:  the caller hashes the collected files only when the walk finished.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}
