//! What:
//!  The object name hash a repository's configuration selects,
//!  SHA-1 or SHA-256,
//! and the name and length each one gives.
//! Why:
//!  Every reader of the object database needs the length of a name
//! and the text `rev-parse --show-object-format` prints,
//! and they must agree with the format the layout read found.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ObjectFormat = 'sha1' | 'sha256';
//! ```

/// The hash algorithms of object names.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ObjectFormat {
    /// 20-byte names,
    /// 40 hexadecimal digits.
    Sha1,
    /// 32-byte names,
    /// 64 hexadecimal digits.
    Sha256,
}

impl ObjectFormat {
    /// The name `rev-parse --show-object-format` prints.
    pub fn name(self) -> &'static str {
        return match self {
            ObjectFormat::Sha1 => "sha1",
            ObjectFormat::Sha256 => "sha256",
        };
    }

    /// The number of hexadecimal digits of one object name.
    pub fn hex_length(self) -> usize {
        return match self {
            ObjectFormat::Sha1 => 40,
            ObjectFormat::Sha256 => 64,
        };
    }

    /// What:
    ///  The format `name` names,
    ///  where `name` is the text `rev-parse --show-object-format` prints,
    ///  and SHA-1 for any other text.
    /// Why:
    ///   A caller holding the captured text needs a format to frame and hash bytes,
    ///  and the capture read that text from Git already:
    ///  a repository is SHA-1 unless Git said `sha256`,
    ///  so a name this reader does not know is read as the default rather than refused.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const fromName = (name: string) => (name === 'sha256' ? 'sha256' : 'sha1');
    /// ```
    pub(crate) fn from_name(name: &str) -> Self {
        // `Self` is this enum, the type the caller's answer must have.
        return if name == Self::Sha256.name() {
            Self::Sha256
        } else {
            Self::Sha1
        };
    }
}
