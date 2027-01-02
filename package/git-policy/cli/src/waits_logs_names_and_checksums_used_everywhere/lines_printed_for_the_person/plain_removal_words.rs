//! What:
//!  One sentence with every record word replaced by plain words.
//! Why:
//!  a removal stop that names a file,
//!  program or commit in the way is still readable to someone who knows only `git commit` and `git push`,
//!  while every backticked command,
//!  path or name keeps its exact spelling.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const plain = text.split('`').map((part, i) => i % 2 === 0 ? REPLACE.reduce((s, [a, b]) => s.replaceAll(a, b), part) : part).join('`');
//! ```

/// What:
///  One sentence with every record word replaced by plain words,
///  leaving backticked names,
///  paths and commands exactly as written.
/// Why:
///  a stop that names a file,
///  program or commit in the way is still readable to someone who knows only `git commit` and `git push`,
///  while every command a person can copy keeps its exact spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plain = text.split('`').map((part, i) => i % 2 === 0 ? REPLACE.reduce((s, [a, b]) => s.replaceAll(a, b), part) : part).join('`');
/// ```
pub(crate) fn plain_removal_words(text: &str) -> String {
    // What: the replacements in the order they must run, so a phrase goes before a word inside it.
    // Why:  `slot's per-slot claim` must become `worktree lock` before `slot` becomes `worktree`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const REPLACEMENTS = [['per-slot claim', 'worktree lock'], ['slot', 'worktree'], ...];
    // ```
    const REPLACEMENTS: &[(&str, &str)] = &[
        ("slot's per-slot claim", "worktree lock"),
        ("per-slot claim", "worktree lock"),
        ("per-slot", "worktree"),
        ("binding record", "record"),
        ("binding", "record"),
        ("managed clone", "managed copy"),
        ("clone", "copy"),
        ("snapshot", "saved point"),
        ("dataset", "saved copy"),
        ("GUID", "id"),
        ("nonce", "request id"),
        ("pool", "storage system"),
        ("claim", "lock"),
        ("destruction plan", "removal record"),
        ("plan", "record"),
        ("slot", "worktree"),
    ];
    // What: the text split at backticks, so an even index is prose and an odd index is a quoted command or path.
    // Why:  replacing inside a quoted command would break the command a person copies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = text.split('`');
    // ```
    let parts: Vec<&str> = text.split('`').collect();
    // What: the rebuilt text, one part at a time.
    // Why:  each prose part is rewritten while each quoted part is copied unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept: string[] = [];
    // ```
    let mut kept: Vec<String> = Vec::with_capacity(parts.len());
    for (index, part) in parts.iter().enumerate() {
        if index % 2 == 1 {
            kept.push(String::from(*part));
            continue;
        }
        let mut changed: String = String::from(*part);
        for (from, to) in REPLACEMENTS {
            changed = changed.replace(from, to);
        }
        kept.push(changed);
    }
    // What: the parts joined back with their backticks.
    // Why:  quoted commands and paths keep the exact bytes they had.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return kept.join('`');
    // ```
    return kept.join("`");
}
