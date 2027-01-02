//! What:
//!     Reads one regular file once,
//!     bounded by what a machine can be sent,
//!     and hashes its bytes.
//! Why:
//!     Every recipe file goes through one pass with one size bound and one digest rule.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading-one-file.ts
//! export function readRegularFile(fsPath: string, relative: string, alreadyRead: number): RecipeFile
//! ```

/// What:
///     `MAX_RECIPE_BYTES` is the largest total the recipe may reach.
/// Why:
///     The read stops before filling memory past what one message can carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAX_RECIPE_BYTES } from './bounds.ts';
/// ```
use crate::bounds::MAX_RECIPE_BYTES;
/// What:
///     `hex_of` turns digest bytes into hexadecimal text.
/// Why:
///     Each file's answer carries the lower-case hex SHA-256 of its bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hex_of } from './hex.ts';
/// ```
use crate::hex::hex_of;
/// What:
///     `RecipeFile` is the shape this function answers.
/// Why:
///     The reader collects these files for the recipe and its digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RecipeFile } from './recipe_file.ts';
/// ```
use crate::recipe_file::RecipeFile;
/// What:
///     `RecipeRefusal` is the error a failed read answers.
/// Why:
///     Every refusal names the file and what is wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RecipeRefusal } from './refusal.ts';
/// ```
use crate::refusal::RecipeRefusal;
/// What:
///     `Digest` gives `Sha256::digest` and `Sha256` is that hash function.
/// Why:
///     A file's content digest is one SHA-256 over its bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use sha2::{
    Digest,
    Sha256,
};
/// What:
///     `fs::symlink_metadata` reads a file's type without following a link and `File` opens its bytes.
/// Why:
///     A link is refused and a regular file is read once with a bounded reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lstatSync, openSync, readSync } from 'node:fs';
/// ```
use std::fs::{
    self,
    File,
};
/// What:
///     `Read` gives `take` and `read_to_end` on the opened file.
/// Why:
///     One bounded read collects the bytes in one pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createReadStream } from 'node:fs';
/// ```
use std::io::Read;
/// What:
///     `PermissionsExt` gives `mode()` on Unix.
/// Why:
///     Whether any execute bit is set is read from the mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statSync } from 'node:fs';
/// ```
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
/// What:
///     `Path` borrows the file's place on disk.
///     The sibling of `PathBuf`,
///     which owns one.
/// Why:
///     The folder reader already holds the path and lends it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type Path = string;
/// ```
use std::path::Path;

/// What:
///     The refusal for a file past the bound.
/// Why:
///     Both the metadata check and the read check answer the same sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tooBig = (path: string) => new RecipeRefusal(`${path}: the recipe is larger than ${MAX_RECIPE_BYTES} bytes, the largest message a machine can be sent`);
/// ```
fn too_big(fs_path: &Path) -> RecipeRefusal {
    return RecipeRefusal::new(format!(
        "{}: the recipe is larger than {MAX_RECIPE_BYTES} bytes, the largest message a machine can be sent",
        fs_path.display()
    ));
}

/// What:
///     Whether any execute bit of a file's mode is set.
/// Why:
///     The digest records whether a machine could execute the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isExecutable = (mode: number) => (mode & 0o111) !== 0;
/// ```
#[cfg(unix)]
fn is_executable(metadata: &fs::Metadata) -> bool {
    return metadata.permissions().mode() & 0o111 != 0;
}

/// What:
///     Whether any execute bit is set where the system has none.
/// Why:
///     The same crate compiles on Windows,
///     where no file has an execute bit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Windows has no execute bit here.
/// ```
#[cfg(not(unix))]
fn is_executable(_metadata: &fs::Metadata) -> bool {
    return false;
}

/// What:
///     `fn read_regular_file` reads one regular file once and answers its bytes,
///     execute bit and SHA-256,
///     or a refusal naming it.
///     The sibling of `read_folder_files`,
///     which hands it each folder entry.
/// Why:
///     Every file of a folder recipe and a single script pass the same bound and hash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRegularFile(fsPath: string, relativePath: string, alreadyRead: number): RecipeFile
/// ```
pub(crate) fn read_regular_file(
    fs_path: &Path,
    relative_path: String,
    already_read: usize,
) -> Result<RecipeFile, RecipeRefusal> {
    let metadata = match fs::symlink_metadata(fs_path) {
        Ok(metadata) => metadata,
        Err(error) => {
            return Err(RecipeRefusal::new(format!(
                "{}: cannot be read: {error}",
                fs_path.display()
            )));
        }
    };
    let file_type = metadata.file_type();
    if file_type.is_symlink() {
        return Err(RecipeRefusal::new(format!(
            "{} is a link; a recipe holds no links",
            fs_path.display()
        )));
    }
    if !file_type.is_file() {
        return Err(RecipeRefusal::new(format!(
            "{} is not a regular file",
            fs_path.display()
        )));
    }
    let remaining: usize = MAX_RECIPE_BYTES.saturating_sub(already_read);
    if metadata.len() > remaining as u64 {
        return Err(too_big(fs_path));
    }
    let file = match File::open(fs_path) {
        Ok(file) => file,
        Err(error) => {
            return Err(RecipeRefusal::new(format!(
                "{}: cannot be read: {error}",
                fs_path.display()
            )));
        }
    };
    let mut limited = file.take((remaining as u64) + 1);
    let mut bytes: Vec<u8> = Vec::new();
    if let Err(error) = limited.read_to_end(&mut bytes) {
        return Err(RecipeRefusal::new(format!(
            "{}: cannot be read: {error}",
            fs_path.display()
        )));
    }
    if bytes.len() > remaining {
        return Err(too_big(fs_path));
    }
    let executable: bool = is_executable(&metadata);
    let digest = Sha256::digest(bytes.as_slice());
    let sha256: String = hex_of(digest.as_slice());
    return Ok(RecipeFile {
        path: relative_path,
        executable,
        bytes,
        sha256,
    });
}
