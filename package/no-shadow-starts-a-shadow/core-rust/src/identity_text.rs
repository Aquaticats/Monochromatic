//! What:
//! The identity text every shadow program carries in a section of its own file,
//! and the macro that puts one program's identity there.
//! Why:
//! A path,
//! a name and a version say nothing about what a file is;
//! this text does,
//! so a shadow can skip another shadow without starting it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const IDENTITY_PREFIX = 'MONOCHROMATIC-SHADOW-IDENTITY/1 ';
//! const IDENTITY_SECTION = '.monochromatic_shadow_identity';
//! export function ownIdentity(): string { /* read the carried bytes */ }
//! ```

/// The name of the ELF section that holds the identity text.
pub const IDENTITY_SECTION: &str = ".monochromatic_shadow_identity";

/// The first words of every identity text;
/// what follows is the program's crate name and version.
pub const IDENTITY_PREFIX: &str = "MONOCHROMATIC-SHADOW-IDENTITY/1 ";

/// What:
/// `const fn copy_into<const LENGTH: usize>(text: &str) -> [u8; LENGTH]` copies a text into an array of its own length,
/// which a `static` needs.
/// Why:
/// A `static` array's length is a constant the compiler reads,
/// and the identity text is built with `concat!` from environment values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function copyInto(text: string): number[] { /* one byte per character for ASCII identity text */ }
/// ```
pub const fn copy_into<const LENGTH: usize>(text: &str) -> [u8; LENGTH] {
    // What: the text as bytes, borrowed from the argument.
    // Why: one byte per character is what the section carries.
    let source: &[u8] = text.as_bytes();
    // What: an array of zero bytes with the constant length the caller names.
    // Why: a `static` array is fixed at compile time and filled in below.
    let mut copy: [u8; LENGTH] = [0; LENGTH];
    // What: the position being copied.
    // Why: the loop reads and writes one position per turn.
    let mut index: usize = 0;
    // What: repeat until every position of the array is written.
    // Why: the caller's text is exactly as long as the array.
    while index < LENGTH {
        // What: copy this one byte.
        // Why: the array holds the text's bytes.
        copy[index] = source[index];
        // What: move to the next position.
        // Why: the next turn writes there.
        index += 1;
    }
    // What: hand the filled array back.
    // Why: the `static` initializer takes it.
    return copy;
}

/// What:
/// `declare_shadow_identity!()` declares a program's own identity text in its ELF section
/// and an `own_identity()` function that reads it.
/// Why:
/// The identity text names the program's own crate and version,
/// built with `env!("CARGO_PKG_NAME")` and `env!("CARGO_PKG_VERSION")` at the call site,
/// while the rule lives once in this crate.
/// The section is `#[used]`,
/// so the program carries it even though no code reads the text directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // at each shadow program's module top level:
/// // const CARRIED = `MONOCHROMATIC-SHADOW-IDENTITY/1 ${packageName} ${packageVersion}`;
/// ```
#[macro_export]
macro_rules! declare_shadow_identity {
    () => {
        /// The identity text this program carries,
        /// written in full so that the compiler places it in the section below.
        const CARRIED_TEXT: &str = concat!(
            "MONOCHROMATIC-SHADOW-IDENTITY/1 ",
            env!("CARGO_PKG_NAME"),
            " ",
            env!("CARGO_PKG_VERSION")
        );
        /// What:
        /// The identity text as bytes,
        /// placed in its own section of the program file.
        /// Why:
        /// Every shadow carries it,
        /// so a candidate on `PATH` that carries it is a shadow whatever its path,
        /// name or version.
        /// `#[used]` keeps the linker from dropping a value nothing reads.
        #[used]
        #[unsafe(link_section = ".monochromatic_shadow_identity")]
        static CARRIED: [u8; CARRIED_TEXT.len()] = $crate::copy_into(CARRIED_TEXT);
        /// What:
        /// `own_identity() -> &'static str` is what this program says it is:
        /// the crate name,
        /// a space and the version.
        /// Why:
        /// The arrival marker and the messages name the shadow with it.
        /// It reads the carried bytes,
        /// so the section is referenced and kept in every build.
        pub fn own_identity() -> &'static str {
            // What: the carried bytes, read through a black box so the compiler keeps the reference.
            // Why: the section must be linked into the program even though only this line reads it.
            let carried: &[u8] = std::hint::black_box(&CARRIED);
            // What: the text after the prefix as UTF-8, or the fallback when it is not UTF-8.
            // Why: the identity text is ASCII that every program of this family reads.
            return std::str::from_utf8(&carried["MONOCHROMATIC-SHADOW-IDENTITY/1 ".len()..])
                .unwrap_or("a shadow");
        }
    };
}
