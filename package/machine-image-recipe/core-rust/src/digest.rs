//! What:
//!     Computes the digest that names a recipe.
//! Why:
//!     It changes exactly when the bytes,
//!     names,
//!     execute bits,
//!     system or base a machine would run change.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // digest.ts
//! export function digestOf(system: System, base: string, files: RecipeFile[]): string
//! ```

/// What:
///     `hex_of` prints digest bytes as lower-case hexadecimal text.
/// Why:
///     The digest keeps the first 32 characters of the final SHA-256.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hex_of } from './hex.ts';
/// ```
use crate::hex::hex_of;
/// What:
///     `RecipeFile` is one file whose path,
///     execute bit and content digest enter the digest.
/// Why:
///     The digest covers every file the folder holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RecipeFile } from './recipe_file.ts';
/// ```
use crate::recipe_file::RecipeFile;
/// What:
///     `System` gives the system's word for the canonical record.
/// Why:
///     The chosen system is part of what a machine prepares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { System } from './system.ts';
/// ```
use crate::system::System;
/// What:
///     `Map` and `Value` build the canonical JSON record.
///     Their sibling is a derived `Serialize` struct,
///     which would need serde's derive crate for one internal record.
/// Why:
///     The record is built in one place and written once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.stringify({ base, files, system }).
/// ```
use serde_json::{
    Map,
    Value,
};
/// What:
///     `Digest` gives `Sha256::digest` and `Sha256` is that hash function.
/// Why:
///     The canonical record is hashed with SHA-256.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use sha2::{
    Digest,
    Sha256,
};

/// How many hexadecimal characters of the final SHA-256 the digest keeps.
const DIGEST_HEX_LENGTH: usize = 32;

/// What:
///     `fn digest_of` builds canonical JSON of the system,
///     base and every file's path,
///     execute bit and content digest,
///     and answers the first 32 hex characters of its SHA-256.
///     The sibling of `hex_of`,
///     which formats the hash it uses.
/// Why:
///     The image name and the "is the image out of date" check compare this one text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function digestOf(system: System, base: string, files: RecipeFile[]): string {
///   const record = { base, files: files.map((file) => ({ executable: file.executable, path: file.path, sha256: file.sha256 })), system: system.word() };
///   return createHash('sha256').update(JSON.stringify(record)).digest('hex').slice(0, 32);
/// }
/// ```
pub(crate) fn digest_of(
    system: System,
    base: &str,
    files: &[RecipeFile],
) -> String {
    let mut file_values: Vec<Value> = Vec::new();
    for file in files {
        let mut entry: Map<String, Value> = Map::new();
        entry.insert(String::from("executable"), Value::Bool(file.executable));
        entry.insert(String::from("path"), Value::String(file.path.clone()));
        entry.insert(String::from("sha256"), Value::String(file.sha256.clone()));
        file_values.push(Value::Object(entry));
    }
    let mut root: Map<String, Value> = Map::new();
    root.insert(String::from("base"), Value::String(base.to_owned()));
    root.insert(String::from("files"), Value::Array(file_values));
    root.insert(
        String::from("system"),
        Value::String(system.word().to_owned()),
    );
    let canonical: String = serde_json::to_string(&Value::Object(root))
        .expect("a JSON value always serializes to text");
    let digest = Sha256::digest(canonical.as_bytes());
    let text: String = hex_of(digest.as_slice());
    return text[..DIGEST_HEX_LENGTH].to_owned();
}
