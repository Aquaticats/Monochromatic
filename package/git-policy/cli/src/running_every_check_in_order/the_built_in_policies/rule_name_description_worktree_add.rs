//! What:
//!  The names one `git worktree add` region creates:
//!  its new branch,
//!  when an option gives one,
//!  and its path's last part.
//! Why:
//!  The owner's answer names `git worktree add` as a command whose names are judged,
//!  and one add makes up to two of them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! worktreeAddNames({ region: ['-b', 'feat/ccc-push', '../ccc-push'] }); // ['feat/ccc-push', 'ccc-push']
//! ```

use crate::running_every_check_in_order::the_built_in_policies::rule_name_description_text::{
    last_path_component,
    text_of,
};
use crate::running_every_check_in_order::the_built_in_policies::rule_name_description_worktree_add_options::{
    AddReading,
    read_a_long_option,
    read_short_options,
};
use std::ffi::OsString;

/// What:
///  `fn read_add({ region }) -> AddReading` walks a `git worktree add` region once.
///  `&[OsString]` borrows the tokens after `add`.
/// Why:
///  The branch's name is an option's value and the worktree's name is an operand,
///  and Git's own option grammar decides which token is which.
/// Gotcha:
///  `--` and `--end-of-options` end the options,
///  a long option's value may follow in the same token after `=`,
///  and a bundled short word such as `-fb` takes the rest of the token or the next one as `b`'s value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAdd({ region }): AddReading;
/// ```
pub(crate) fn read_add(region: &[OsString]) -> AddReading {
    let mut reading: AddReading = AddReading {
        branch: None,
        // What: `Vec::<OsString>::new()` is an empty list the walk fills.
        // Why: The operands come in the order Git reads them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // operands: [],
        // ```
        operands: Vec::<OsString>::new(),
    };
    // What: `.iter()` walks the tokens; `mut` allows `.next()` to advance the same walk when a value is skipped.
    // Why: A value written as the next token belongs to its option.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tokens = region[Symbol.iterator]();
    // ```
    let mut tokens = region.iter();
    while let Some(token) = tokens.next() {
        let bytes: &[u8] = token.as_encoded_bytes();
        if (bytes == b"--") || (bytes == b"--end-of-options") {
            // What: `.extend(tokens.by_ref())` moves the rest of the walk into the operand list;
            // `by_ref()` lends the walk instead of consuming it.
            // Why: Everything after the separator is an operand, however it is spelled.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const rest of tokens) reading.operands.push(rest);
            // break;
            // ```
            reading.operands.extend(tokens.by_ref().cloned());
            break;
        }
        if let Some(long) = bytes.strip_prefix(b"--") {
            read_a_long_option(long, &mut tokens, &mut reading);
            continue;
        }
        if bytes.starts_with(b"-") && (bytes != b"-") {
            read_short_options(&bytes[1..], &mut tokens, &mut reading);
            continue;
        }
        reading.operands.push(token.clone());
    }
    return reading;
}

/// What:
///  `fn worktree_add_names({ region }) -> Vec<String>` answers the names one `git worktree add` creates:
///  its new branch's name when an option gives one,
///  and the last part of the path it names.
/// Why:
///  The owner's answer names `git worktree add` as a command whose names are judged,
///  and one add makes up to two of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function worktreeAddNames({ region }): string[];
/// ```
pub(crate) fn worktree_add_names(region: &[OsString]) -> Vec<String> {
    let reading: AddReading = read_add(region);
    // What: `Vec::<String>::new()` holds the names in the order the command writes them.
    // Why: The branch's name is read before the path's, and the first refused name is the one reported.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names: string[] = [];
    // ```
    let mut names: Vec<String> = Vec::<String>::new();
    if let Some(branch) = reading.branch {
        names.push(branch);
    }
    let Some(path) = reading.operands.first() else {
        return names;
    };
    let component: &[u8] = last_path_component(path.as_encoded_bytes());
    let Some(name) = text_of(component) else {
        return names;
    };
    names.push(name);
    return names;
}
