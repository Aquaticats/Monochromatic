//! What:
//! The one name a uv tool is known by,
//! computed the way uv computes it.
//! Why:
//! uv files a tool under the name it normalises,
//! and its rule folds every run of `-`,
//! `_` and `.` into one hyphen and lower-cases the rest
//! (PEP 503,
//! "Normalize Names",
//! which uv's `crates/uv-normalize/src/lib.rs`,
//! `normalize`,
//! implements,
//! and `crates/uv-tool/src/lib.rs`,
//! `tool_dir`,
//! relies on by keying the folder with a `PackageName`).
//! So `foo_bar`,
//! `foo.bar` and `Foo-Bar` are one tool,
//! and a comparison that lower-cases alone reads three tools where uv reads one:
//! another worktree's lock that spells a tool another way named nothing the record knew,
//! and the checkout's row leaving removed the tool that lock still asks for
//! (the second-pass read of `0.2.7-alpha.26`,
//! M2).
//! Every place this crate compares a uv name goes through this function,
//! so the listing,
//! the record and the raw lock reader cannot disagree.
//! A caller imports from `manager_installs` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function theUvName(name: string): string;  // re.sub(r'[-_.]+', '-', name).toLowerCase()
//! ```

/// What:
/// The name uv knows `name` by:
/// every run of `-`,
/// `_` and `.` becomes one `-`,
/// and every upper-case letter becomes its lower-case one.
/// Why:
/// uv's own key for a tool's folder and for the name `uv tool list` prints is this text,
/// so this is the only comparison that answers what uv would answer,
/// and it runs in one pass over the name so a lock of any size costs one read per name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theUvName(name: string): string {
///   return name.replace(/[-_.]+/g, '-').toLowerCase();
/// }
/// ```
pub fn the_uv_name(name: &str) -> String {
    let mut folded: String = String::with_capacity(name.len());
    let mut after_a_separator: bool = false;
    for character in name.chars() {
        if matches!(character, '-' | '_' | '.') {
            if !after_a_separator {
                folded.push('-');
                after_a_separator = true;
            }
            continue;
        }
        after_a_separator = false;
        folded.push(character.to_ascii_lowercase());
    }
    return folded;
}
