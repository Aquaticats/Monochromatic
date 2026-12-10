//! What:
//!  In-process answers for the reference command lines the wrapper issues:
//! `rev-parse --verify --quiet <ref>^{commit}`,
//!  `for-each-ref --format=%(refname)%00%(objectname)%00%(symref)` and
//!  `rev-parse --abbrev-ref --symbolic-full-name @{upstream}`.
//! Why:
//!  Each reads only the configuration files,
//! `HEAD`,
//! the loose and packed refs and at most a few objects;
//!  every case where Git's output depends on more (a linked worktree,
//! a conditional include,
//! a rewritten URL,
//! an
//!  ambiguous short name,
//! a broken ref) is `None`,
//! which starts Git.
//!  The two configuration answers this file held
//!  (`config --list` and `remote get-url`)
//!  are `the_configuration_listing_and_a_remote_address.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = referenceAnswer(context, parsed); // undefined: start Git
//! ```

#![cfg(unix)]

// Whether `byte` is a newline.
// The answer is the shared one: `is_line_feed_byte`.
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_line_feed_byte;

use crate::reading_what_git_saved_on_disk::reading_git_settings_from_files::merged_configuration_listing::ListedEntry;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::{
    ObjectKind,
    from_hex,
};
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_object_database::ObjectDatabase;
use crate::running_the_real_git_program::answering_questions_without_starting_git::query_request_answer_and_context::{
    Answer,
    Context,
    Parsed,
    flags_are,
};
use crate::reading_what_git_saved_on_disk::reading_branches_tags_and_markers::refs_in_files::{
    Lookup,
    RefValue,
    Refs,
    is_listable_ref_name,
};
use crate::running_the_real_git_program::answering_questions_without_starting_git::the_configuration_listing_and_a_remote_address::{
    listing,
    messages_are_english,
};

/// The `--format` text of the one listing the wrapper asks for.
const LISTING_FORMAT: &str = "--format=%(refname)%00%(objectname)%00%(symref)";

/// How many refs a `for-each-ref` listing answers in process;
/// a repository above this count starts Git.
/// Why:
///   Every ref the listing prints is checked against the object database,
///  because Git drops a ref whose object is missing (`warning: ignoring broken ref`)
///  and the answer must drop it too,
///  and that check is one pack-index lookup per ref.
///   Measured on 2026-11-09 (release profile,
///  arms alternating in one binary,
///  this repository:
/// 1442 refs,
///  four packs of 514k objects,
///  load average 61 to 84):
///  the answer took 7.1 ms at the median against 3.8 ms for `git for-each-ref`,
///  and 4.3 ms of it was that check,
///  after the check was changed to ask the packs before the loose paths.
///  The layout and the ref walk alone take 1.8 ms,
///  so the two meet near 490 refs by the measured per-ref cost (3.5 us) and the answer loses above them.
///   This limit sits well below that meeting point,
///  because a larger object database makes each check dearer than it is here,
///  and the Git start it is compared against is a constant.
const REF_LISTING_LIMIT: usize = 256;

/// How many tag levels are peeled.
const PEEL_LIMIT: usize = 8;

/// The refs of a context whose worktree owns the shared directory;
/// `None` for a linked worktree.
fn shared_refs(context: &Context) -> Option<Refs> {
    if context.layout.git_dir != context.layout.common_dir {
        return None;
    }
    return Some(Refs::new(
        context.layout.common_dir.as_path(),
        context.layout.object_format.hex_length(),
    ));
}

/// Every value of `key` among the listed entries,
/// in order.
fn values_of<'a>(
    listed: &'a [ListedEntry],
    key: &str,
) -> Vec<&'a Option<Vec<u8>>> {
    let mut values: Vec<&'a Option<Vec<u8>>> = Vec::new();
    for item in listed {
        if item.entry.key == key {
            values.push(&item.entry.value);
        }
    }
    return values;
}

/// Whether the symbolic ref target `name` is a plain,
/// non-symbolic ref or does not exist yet;
///  Git follows a chain of symbolic refs,
/// so a target that is itself symbolic is left to it.
fn is_terminal(
    refs: &Refs,
    name: &str,
) -> bool {
    return matches!(
        refs.lookup(name),
        Lookup::Missing | Lookup::Found(RefValue::Direct(_))
    );
}

/// The commit a ref name peels to,
/// through at most a few tags.
fn peel_to_commit(
    database: &ObjectDatabase,
    context: &Context,
    start: &str,
) -> Option<String> {
    let mut current: Vec<u8> = from_hex(start.as_bytes(), context.layout.object_format)?;
    for _ in 0..PEEL_LIMIT {
        let object = database.read(current.as_slice())?;
        match object.kind {
            ObjectKind::Commit => {
                return Some(crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::to_hex(
                    current.as_slice(),
                ));
            }
            ObjectKind::Tag => {
                let first: &[u8] = object.bytes.split(is_line_feed_byte).next()?;
                current = from_hex(
                    first.strip_prefix(b"object ")?,
                    context.layout.object_format,
                )?;
            }
            ObjectKind::Tree | ObjectKind::Blob => return None,
        }
    }
    return None;
}

/// `for-each-ref` with the one format the wrapper uses.
pub(crate) fn for_each_ref(
    context: &Context,
    parsed: &Parsed<'_>,
) -> Option<Answer> {
    if parsed.flags != [LISTING_FORMAT] || !parsed.operands.is_empty() || !parsed.specs.is_empty() {
        return None;
    }
    let refs: Refs = shared_refs(context)?;
    // Past this count the answer takes longer than the Git start it saves, so Git answers.
    //  The packed file is counted before anything else,
    //  because opening the database and walking `refs/` are the costs this check exists to avoid.
    if refs.packed_ref_count()? > REF_LISTING_LIMIT {
        return None;
    }
    let database: ObjectDatabase = context.database()?;
    let listing: Vec<(String, RefValue)> = refs.list()?;
    // Loose refs are counted only now, because counting them means walking `refs/`;
    //  a repository whose count is this high because of loose refs is declined before one object is checked.
    if listing.len() > REF_LISTING_LIMIT {
        return None;
    }
    let mut stdout: Vec<u8> = Vec::new();
    for (name, value) in listing {
        let (object, symref): (String, &str) = match &value {
            RefValue::Direct(object) => (object.clone(), ""),
            RefValue::Symbolic(target) if is_terminal(&refs, target.as_str()) => {
                (refs.resolve(name.as_str())?, target.as_str())
            }
            RefValue::Symbolic(_) => return None,
        };
        // Git skips, with a warning, a ref whose object is missing; that case is left to it.
        if !database.contains(from_hex(object.as_bytes(), context.layout.object_format)?.as_slice())
        {
            return None;
        }
        stdout.extend_from_slice(format!("{name}\0{object}\0{symref}\n").as_bytes());
    }
    return Some(Answer {
        stdout,
        stderr: Vec::new(),
        code: 0,
    });
}

/// Whether some ref spelled `prefix` + `short` exists,
/// which would make the short name ambiguous.
fn shadowed(
    refs: &Refs,
    prefix: &str,
    short: &str,
) -> Option<bool> {
    let name: String = format!("{prefix}{short}");
    if !is_listable_ref_name(name.as_str()) {
        return Some(false);
    }
    return match refs.lookup(name.as_str()) {
        Lookup::Missing => Some(false),
        Lookup::Found(_) => Some(true),
        Lookup::Unsure => None,
    };
}

/// The tracking ref a fetch refspec maps `merge` to.
pub(crate) fn tracking_ref(
    listed: &[ListedEntry],
    remote: &str,
    merge: &str,
) -> Option<String> {
    let key: String = format!("remote.{remote}.fetch");
    for item in listed {
        if item.entry.key != key {
            continue;
        }
        let spec: &str = std::str::from_utf8(item.entry.value.as_deref()?).ok()?;
        let (source, destination) = spec.strip_prefix('+').unwrap_or(spec).split_once(':')?;
        match (source.split_once('*'), destination.split_once('*')) {
            (Some((head, tail)), Some((to_head, to_tail))) => {
                if let Some(rest) = merge.strip_prefix(head)
                    && let Some(middle) = rest.strip_suffix(tail)
                {
                    return Some(format!("{to_head}{middle}{to_tail}"));
                }
            }
            (None, None) if source == merge => return Some(destination.to_string()),
            _ => {}
        }
    }
    return None;
}

/// `rev-parse --abbrev-ref --symbolic-full-name @{upstream}` for a branch with a plain upstream,
/// or none at all.
fn upstream(context: &Context) -> Option<Answer> {
    let refs: Refs = shared_refs(context)?;
    let head = match refs.lookup_head(context.layout.git_dir.as_path()) {
        Some(RefValue::Symbolic(target)) => target,
        _ => return None,
    };
    let branch: &str = head.strip_prefix("refs/heads/")?;
    // A `HEAD` that names a branch which is itself symbolic follows the chain in Git.
    if !is_terminal(&refs, head.as_str()) {
        return None;
    }
    let listed: Vec<ListedEntry> = listing(context)?;
    let remotes = values_of(listed.as_slice(), &format!("branch.{branch}.remote"));
    let merges = values_of(listed.as_slice(), &format!("branch.{branch}.merge"));
    // More than one entry is a multi-valued setting whose choice Git makes; the reader declines it.
    let (remote_value, merge_value) = (remotes.as_slice(), merges.as_slice());
    let ([Some(remote)], [Some(merge)]) = (remote_value, merge_value) else {
        if remote_value.is_empty()
            && merge_value.is_empty()
            && messages_are_english(context.variables.as_slice())
        {
            let message: String = format!("fatal: no upstream configured for branch '{branch}'\n");
            return Some(Answer {
                stdout: Vec::new(),
                stderr: message.into_bytes(),
                code: 128,
            });
        }
        return None;
    };
    let remote_name: &str = std::str::from_utf8(remote.as_slice()).ok()?;
    let merge_name: &str = std::str::from_utf8(merge.as_slice()).ok()?;
    if remote_name == "." || !is_listable_ref_name(merge_name) {
        return None;
    }
    let tracking: String = tracking_ref(listed.as_slice(), remote_name, merge_name)?;
    let short: &str = tracking.strip_prefix("refs/remotes/")?;
    // The tracking ref must exist and resolve, not be a symbolic ref that points nowhere.
    refs.resolve(tracking.as_str())?;
    // The first of Git's lookup rules is the bare name itself, a file in the Git directory.
    if std::fs::symlink_metadata(context.layout.common_dir.join(short)).is_ok() {
        return None;
    }
    for prefix in ["refs/", "refs/tags/", "refs/heads/"] {
        if shadowed(&refs, prefix, short)? {
            return None;
        }
    }
    if shadowed(&refs, "refs/remotes/", &format!("{short}/HEAD"))? {
        return None;
    }
    return Some(Answer {
        stdout: format!("{short}\n").into_bytes(),
        stderr: Vec::new(),
        code: 0,
    });
}

/// `symbolic-ref --quiet HEAD`:
/// the branch `HEAD` names,
/// or a silent failure for a detached `HEAD`.
pub(crate) fn symbolic_ref(
    context: &Context,
    parsed: &Parsed<'_>,
) -> Option<Answer> {
    if !flags_are(&parsed.flags, &["--quiet"], &[])
        || parsed.operands != [b"HEAD".as_slice()]
        || !parsed.specs.is_empty()
    {
        return None;
    }
    let refs: Refs = shared_refs(context)?;
    return match refs.lookup_head(context.layout.git_dir.as_path())? {
        // Git follows a chain of symbolic refs and prints the last; a target that is symbolic is left to it.
        RefValue::Symbolic(target) if !is_terminal(&refs, target.as_str()) => None,
        RefValue::Symbolic(target) => Some(Answer {
            stdout: format!("{target}\n").into_bytes(),
            stderr: Vec::new(),
            code: 0,
        }),
        RefValue::Direct(_) => Some(Answer {
            stdout: Vec::new(),
            stderr: Vec::new(),
            code: 1,
        }),
    };
}

/// `rev-parse --verify --quiet <ref>^{commit}` and the upstream query.
pub(crate) fn rev_parse(
    context: &Context,
    parsed: &Parsed<'_>,
) -> Option<Answer> {
    if !parsed.specs.is_empty() || parsed.operands.len() != 1 {
        return None;
    }
    if parsed.operands[0] == b"@{upstream}" {
        if !flags_are(
            &parsed.flags,
            &["--abbrev-ref", "--symbolic-full-name"],
            &[],
        ) {
            return None;
        }
        return upstream(context);
    }
    if !flags_are(&parsed.flags, &["--verify", "--quiet"], &[]) {
        return None;
    }
    let name: &str = std::str::from_utf8(parsed.operands[0])
        .ok()?
        .strip_suffix("^{commit}")?;
    let refs: Refs = shared_refs(context)?;
    let object: String = refs.resolve(name)?;
    let database: ObjectDatabase = context.database()?;
    let commit: String = peel_to_commit(&database, context, object.as_str())?;
    return Some(Answer {
        stdout: format!("{commit}\n").into_bytes(),
        stderr: Vec::new(),
        code: 0,
    });
}

#[cfg(test)]
#[path = "reference_and_configuration_answers_tests.rs"]
mod tests;
