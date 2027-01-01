//! What:
//!  Reading one file's text when it exists and answering nothing when it does not.
//! Why:
//!  The mover skips files a previous step of a move already carried away,
//!  and the TypeScript treats only missing-path errors as absence.
//!  Captured from `textOrNothing` in `native-source-folder-move-applying-a-move.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { textOrNothing } from './native-source-folder-move-applying-a-move.ts';
//! ```

/// Import the filesystem reader.
use std::fs;
/// Import paths for injected roots.
use std::path::Path;

/// Whether a filesystem error means the path does not stand there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isMissingPathError({ error });
/// ```
pub(crate) fn is_missing_path_error(error: &std::io::Error) -> bool {
    return error.kind() == std::io::ErrorKind::NotFound || error.raw_os_error() == Some(20);
}

/// A file's text,
/// or nothing when the file does not stand there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// textOrNothing({ path });
/// ```
pub fn text_or_nothing(path: &Path) -> Result<Option<String>, std::io::Error> {
    return match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) => {
            if is_missing_path_error(&error) {
                return Ok(None);
            }
            return Err(error);
        }
    };
}
