//! What:
//! Says what is wrong in a rule file and in which rule or string of it.
//! Why:
//! A person finds a rule by its name,
//! and the name stays right when lines are added in front of it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Part = { file: number; label: string };
//! type Mistake = { part: Part; message: string };
//! ```

/// What:
/// Import the path that can be kept.
/// `PathBuf` is a file path that owns its text.
/// Its sibling `Path` is the same thing,
/// only lent.
/// Why:
/// The path of a file is kept as long as its rules are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// What:
/// A rule or a named string and the file it is in,
/// or a whole file when `label` is empty.
/// `usize` is the whole number type for positions in a list;
/// its siblings such as `u32` and `u64` would have to be converted first.
/// Why:
/// Everything made from a rule can say where it came from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Part = { file: number; label: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Part {
    /// Which file,
    /// as a position in the list of files.
    pub file: usize,
    /// What to call it,
    /// such as `rule "claude-yolo"`.
    pub label: String,
}

/// What:
/// Something wrong in a rule file.
/// Why:
/// All of them are collected,
/// so a person can fix them in one go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Mistake = { part: Part; message: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Mistake {
    /// Where to look.
    pub part: Part,
    /// What is wrong there,
    /// in words for the person who wrote the rule.
    pub message: String,
}

/// What:
/// Makes a mistake out of a part and a text.
/// Why:
/// Most mistakes are found while the part is only lent,
/// so it has to be copied,
/// and that is written once here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mistakeIn = (part: Part, message: string): Mistake => ({ part, message });
/// ```
pub fn mistake_in(
    part: &Part,
    message: String,
) -> Mistake {
    return Mistake {
        part: part.clone(),
        message,
    };
}

/// What:
/// The path and content hash of one rule file.
/// Why:
/// A mistake is reported again when its file changes,
/// so the hash is kept beside the path.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceMeta {
    /// Where the file is.
    pub path: PathBuf,
    /// A number that changes with the text of the file,
    /// so its mistakes are shown again after an edit.
    pub hash: u64,
}

/// What:
/// A small stable hash of a file's bytes for the reported-mistake state.
/// Why:
/// The state only needs to answer whether the file changed;
/// it never stores the typed line.
pub fn content_hash(bytes: &[u8]) -> u64 {
    // What:
    // `u64` is a whole number of 64 bits,
    // and `0x` starts a hexadecimal one.
    // Why:
    // This is the FNV-1a hash,
    // and its authors chose this number and the factor.
    // Nobody attacks a file they wrote themselves,
    // so a stronger and longer hash would bring nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let hash = 0xcbf29ce484222325n;
    // ```
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        // Each byte is mixed into the lowest bits,
        // and the multiplication spreads it over all of them.
        hash ^= u64::from(*byte);
        // What:
        // `wrapping_mul` multiplies and drops what does not fit into 64 bits.
        // Why:
        // A plain `*` takes that for a mistake in the program and can end it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // hash = BigInt.asUintN(64, hash * 0x100000001b3n);
        // ```
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    return hash;
}
