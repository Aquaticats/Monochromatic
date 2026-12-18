//! What:
//!  The named paths Git itself would store as other bytes than the worktree holds:
//!  a path a clean filter rewrites,
//!  and a path whose `text` or `eol` attribute lets Git change its line endings,
//!  when its bytes hold a carriage return.
//! Why:
//!  The staging beside this reads the worktree's bytes and writes them,
//!  and Git's own `git add` runs the filter first,
//!  so a path whose stored bytes differ from the worktree's is left to `git add` and keeps today's answer.
//!  One `git check-attr` start answers the whole selection,
//!  which is the same question Git asks for itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const rows = await git(['check-attr', '-z', '--stdin', 'filter', 'text', 'eol'], { input: spelled });
//! return new Map(rows.map(([path, attribute, value]) => [path, rewriteOf(attribute, value)]));
//! ```

/// The transaction's one way to start Git and read what it answered.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
/// The context a step runs in,
/// the request it is asked with,
/// and the answer it gave.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
/// `OsString` owns one word of a Git command line.
use std::ffi::OsString;
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// What:
///  What Git itself would do to a named file's bytes before storing them.
/// Why:
///  A clean filter rewrites them,
///  a line-ending attribute may,
///  and a path either way is left to `git add`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Rewrite = 'asItStands' | 'filtered' | 'maybeLineEndings';
/// ```
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum Rewrite {
    /// Git would store the worktree's bytes.
    AsItStands,
    /// A clean filter rewrites them,
    /// whatever they hold.
    Filtered,
    /// A line-ending attribute applies,
    /// so Git may rewrite them when they hold a carriage return.
    MaybeLineEndings,
}

/// What:
///  The paths among `spelled` that Git itself would store as other bytes than the worktree holds:
///  a path a clean filter rewrites,
///  and a path whose `text` or `eol` attribute lets Git change its line endings and
///  whose bytes hold a carriage return.
/// Why:
///  This staging writes the bytes it reads,
///  and Git's own `git add` would run the filter first,
///  so a path whose stored bytes differ from the worktree's is left to `git add` and keeps today's answer.
///  One `git check-attr` start answers the whole selection,
///  which is the same question Git asks for itself.
///  A start that fails,
///  and an attribute this reader does not understand,
///  decline the whole route:
///  the commit then takes the path it took before this staging existed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rows = await git(['check-attr', '-z', '--stdin', 'filter', 'text', 'eol'], { input: spelled });
/// return rows.filter(([path, attr, value]) => attr === 'filter' ? named(value) : (attr !== 'filter' && set(value)));
/// ```
pub(crate) fn paths_git_would_rewrite(
    context: &GitContext,
    cwd: &Path,
    real_index: &Path,
    spelled: &[Vec<u8>],
) -> Option<std::collections::BTreeMap<Vec<u8>, Rewrite>> {
    if spelled.is_empty() {
        return Some(std::collections::BTreeMap::new());
    }
    // What: the attribute names stand before no `--`, because `--stdin` reads the paths and Git refuses the form that
    //  names attributes after one (`error: No attribute specified`).
    // Why:  this is the one spelling that answers for a list of paths in one start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // git(['check-attr', '-z', '--stdin', 'filter', 'text', 'eol'], { input: paths })
    // ```
    let arguments: Vec<OsString> = ["check-attr", "-z", "--stdin", "filter", "text", "eol"]
        .iter()
        .map(OsString::from)
        .collect();
    let mut request: GitRequest = crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::private_index_request::indexed_request(
        context,
        cwd,
        arguments.as_slice(),
        Some(real_index),
        None,
    );
    let mut input: Vec<u8> = Vec::new();
    for path in spelled {
        input.extend_from_slice(path.as_slice());
        input.push(0);
    }
    request.input = Some(input);
    let output: GitOutput = run_git(context, &request).ok()?;
    if !output.succeeded() {
        return None;
    }
    let mut fields: Vec<&[u8]> = Vec::new();
    for field in output.stdout.split(byte_is_nul) {
        if field.is_empty() && fields.is_empty() {
            continue;
        }
        fields.push(field);
    }
    let mut verdicts: std::collections::BTreeMap<Vec<u8>, Rewrite> =
        std::collections::BTreeMap::new();
    let mut at: usize = 0;
    while at + 2 < fields.len() {
        let path: Vec<u8> = fields[at].to_vec();
        let attribute: &[u8] = fields[at + 1];
        let value: &[u8] = fields[at + 2];
        at += 3;
        let entry: &mut Rewrite = verdicts.entry(path).or_insert(Rewrite::AsItStands);
        let asked: bool = value != b"unspecified";
        if attribute == b"filter" && asked && value != b"unset" {
            *entry = Rewrite::Filtered;
            continue;
        }
        if (attribute == b"text" || attribute == b"eol") && asked && *entry == Rewrite::AsItStands {
            *entry = Rewrite::MaybeLineEndings;
        }
    }
    return Some(verdicts);
}

/// What:
///  Whether one byte is the NUL that ends a path in Git's name list.
/// Why:
///  `slice::split` asks a named function rather than a closure this crate cannot keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function byteIsNul(byte: number): boolean {
///   return byte === 0;
/// }
/// ```
fn byte_is_nul(byte: &u8) -> bool {
    return *byte == 0;
}
