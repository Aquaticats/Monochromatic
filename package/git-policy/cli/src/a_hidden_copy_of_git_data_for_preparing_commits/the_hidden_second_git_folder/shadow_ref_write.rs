//! What:
//!  The shadow ref store:
//!  the snapshot of every real ref as one `packed-refs` file,
//!  the private target ref,
//!  symbolic refs,
//!  and the private `HEAD`.
//! Why:
//!  Hooks resolve tags,
//! other branches and remote-tracking refs as they stood at invocation.
//!  With the files backend the snapshot is one `packed-refs` file and the private target is a loose ref,
//!  which takes precedence over a packed entry;
//!  with reftable the snapshot is one `update-ref --stdin` transaction.
//!  A reference name is bytes,
//!  so a valid name that is not text reaches the shadow unchanged and never refuses the snapshot.
//! What the snapshot is read from is `shadow_refs.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await writeShadowRefs({ gitPath, cwd, shadowPath, capture });
//! ```

/// Private file writes for the snapshot,
/// published whole and not synced.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_private_file_unsynced;
/// A reference name as the bytes Git printed it.
use crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName;
/// The operating-system name of a name given as bytes.
use crate::safe_file_saving::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::os_from_path_bytes;
/// One shadow Git start,
/// one real Git start,
/// and their failure text.
use crate::waits_logs_names_and_checksums_used_everywhere::naming_a_hidden_git_folder_and_the_requests_that_run_git_inside_it::shadow_git::shadow_request;
/// The refs the store is written from,
/// and how a symbolic ref's chain ends.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_refs::{
    RefSnapshotEntry,
    SYMBOLIC_REF_CHAIN_LIMIT,
    SnapshotSources,
    list_real_refs_from,
};
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git_checked;
/// The runner every Git start of a transaction goes through.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitFailure,
    GitRequest,
};
/// Journal enums:
/// the ref backend,
/// the base and the symbolic `HEAD` at invocation.
use crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::{
    Base,
    RefFormat,
    SymbolicHead,
};
/// Owned argument text,
/// for a reference name that is bytes.
use std::ffi::OsString;
/// `Path`/`PathBuf` are borrowed/owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// Header Git writes for a sorted `packed-refs` file without peeled lines.
///  The trailing space matches Git's own writer,
/// which older readers require.
pub const PACKED_REFS_HEADER: &str = "# pack-refs with: sorted \n";

/// The failure for a `packed-refs` file that could not be written.
/// `map_err` takes this function by path.
fn packed_refs_failure(error: std::io::Error) -> GitFailure {
    return GitFailure(format!("writing packed-refs failed: {error}"));
}

/// What:
///  Formats the files-backend snapshot of every direct ref except the private target.
/// Why:
///   The target is written loose,
/// so a packed copy would only be shadowed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// formatPackedRefs({ refs, targetRef });
/// ```
pub fn format_packed_refs(
    refs: &[RefSnapshotEntry],
    target_ref: &RefName,
) -> Vec<u8> {
    let mut text: Vec<u8> = PACKED_REFS_HEADER.as_bytes().to_vec();
    for entry in refs {
        if !(entry.symref.is_empty() && entry.name.as_slice() != target_ref.bytes()) {
            continue;
        }
        text.extend_from_slice(entry.oid.as_bytes());
        text.push(b' ');
        text.extend_from_slice(entry.name.as_slice());
        text.push(b'\n');
    }
    return text;
}

/// What:
///  The bytes of a direct ref's file:
/// the object name and a line feed.
/// Why:
///   That is the whole of a loose ref on the files backend,
///  so a ref the wrapper writes is the ref Git reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.from(`${oid}\n`)
/// ```
fn direct_ref_value(oid: &str) -> Vec<u8> {
    let mut bytes: Vec<u8> = oid.as_bytes().to_vec();
    bytes.push(b'\n');
    return bytes;
}

/// What:
///  The bytes of a symbolic ref's file:
/// `ref:` ,
///  the target and a line feed.
/// Why:
///   The target is bytes,
/// because a reference name is,
///  and a name that is not text reaches the shadow unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.concat([Buffer.from('ref: '), target, Buffer.from('\n')])
/// ```
fn symbolic_ref_value(target: &[u8]) -> Vec<u8> {
    let mut bytes: Vec<u8> = b"ref: ".to_vec();
    bytes.extend_from_slice(target);
    bytes.push(b'\n');
    return bytes;
}

/// What:
///  Writes one loose ref of a shadow,
///  replacing what the name already holds.
/// Why:
///   A second attempt of the same transaction finds what the first one wrote,
/// and a shadow's own `HEAD` is written by the skeleton before this,
///  so a ref write replaces.
///  The parents are made only when the write finds none:
/// a snapshot ref such as `refs/remotes/origin/HEAD` lives packed in the real repository,
///  so the shadow can hold no directory for it.
///  The shadow is thrown away when its transaction ends and recovery removes it whole,
/// so a torn ref file changes no outcome and none is synced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(join(shadow, name), bytes).catch(async (error) => { if (error.code !== 'ENOENT') throw error; await mkdir(dirname(path), { recursive: true }); await writeFile(path, bytes); });
/// ```
fn write_loose_ref(
    shadow: &Path,
    name: &OsString,
    value: &[u8],
) -> std::io::Result<()> {
    let path: PathBuf = shadow.join(name);
    return match std::fs::write(path.as_path(), value) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let Some(parent) = path.parent() else {
                return Err(error);
            };
            std::fs::create_dir_all(parent)?;
            std::fs::write(path.as_path(), value)
        }
        other => other,
    };
}

/// What:
///  Turns the result of one ref write into the failure a commit reports.
/// Why:
///   Both kinds of loose ref report the same way,
/// and a named function stands where a closure that built
///  that text stood.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refFailure(error: Error): GitFailure; // new GitFailure(`writing a shadow ref failed: ${error}`)
/// ```
fn ref_failure(error: std::io::Error) -> GitFailure {
    return GitFailure(format!("writing a shadow ref failed: {error}"));
}

/// What:
///  The target of a real symbolic ref,
///  or `None` when that name is a direct ref.
/// Why:
///   The walk over a chain asks this once per step;
/// a named function stands where a closure the linter refuses stood.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const symbolicTargetOf = (refs, name) => refs.find((e) => e.symref && e.name === name)?.symref;
/// ```
fn symbolic_target_of<'refs>(
    refs: &'refs [RefSnapshotEntry],
    name: &[u8],
) -> Option<&'refs [u8]> {
    for entry in refs {
        if !entry.symref.is_empty() && entry.name.as_slice() == name {
            return Some(entry.symref.as_slice());
        }
    }
    return None;
}

/// What:
///  The name a loose ref write ends at,
///  following the real repository's symbolic refs.
/// Why:
///   `git update-ref <ref> <oid>` follows a symbolic ref and writes the ref it names,
/// and a branch can itself be a symbolic ref to another branch;
/// a direct write at the first name would collapse that chain into a direct ref
///  that a hook could tell apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const targetOf = (refs, name) => { for (let step = 0; step < LIMIT; step++) { const symref = symbolicTargetOf(refs, name); if (!symref) return name; name = symref; } throw new GitFailure(`symbolic ref chain ${name} is too long`); };
/// ```
fn end_of_symbolic_chain(
    refs: &[RefSnapshotEntry],
    name: &[u8],
) -> Result<Vec<u8>, GitFailure> {
    let mut current: Vec<u8> = name.to_vec();
    for _step in 0..SYMBOLIC_REF_CHAIN_LIMIT {
        let Some(target) = symbolic_target_of(refs, current.as_slice()) else {
            return Ok(current);
        };
        current = target.to_vec();
    }
    return Err(GitFailure(format!(
        "the symbolic ref {} does not end within {SYMBOLIC_REF_CHAIN_LIMIT} steps, as Git refuses one that long",
        String::from_utf8_lossy(name)
    )));
}

/// What:
///  Writes the files backend's `HEAD`,
///  and the private target ref it names.
/// Why:
///   `HEAD` and a loose ref are two small files,
/// and Git reads them directly;
/// the reference update and the symbolic ref that wrote them were two Git starts
///  per commit for a few bytes each.
///  The target is written where the chain of symbolic refs ends,
///  as the `git update-ref` this replaces wrote it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeLooseRef(shadow, endOfChain(refs, target), `${oid}\n`); await writeLooseRef(shadow, 'HEAD', `ref: ${target}\n`);
/// ```
fn write_files_shadow_head(
    shadow: &Path,
    symbolic_head: &SymbolicHead,
    base: &Base,
    refs: &[RefSnapshotEntry],
) -> Result<(), GitFailure> {
    let head: OsString = OsString::from("HEAD");
    match symbolic_head {
        SymbolicHead::Branch(reference) => {
            if let Base::Commit(oid) = base {
                let target: Vec<u8> = end_of_symbolic_chain(refs, reference.bytes())?;
                write_loose_ref(
                    shadow,
                    &os_from_path_bytes(target.as_slice()),
                    direct_ref_value(oid).as_slice(),
                )
                .map_err(ref_failure)?;
            }
            write_loose_ref(
                shadow,
                &head,
                symbolic_ref_value(reference.bytes()).as_slice(),
            )
            .map_err(ref_failure)?;
            return Ok(());
        }
        SymbolicHead::Detached => {
            let Base::Commit(oid) = base else {
                return Err(GitFailure(String::from(
                    "A detached HEAD has no unborn preparation base.",
                )));
            };
            write_loose_ref(shadow, &head, direct_ref_value(oid).as_slice())
                .map_err(ref_failure)?;
            return Ok(());
        }
    }
}

/// What:
///  Points the shadow `HEAD` at the private target:
///  symbolic to the branch,
/// or detached at the base.
/// Why:
///   A detached `HEAD` needs a base,
/// and an unborn branch has no object to write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeShadowHead({ gitPath, shadowPath, symbolicHead, base });
/// ```
fn write_shadow_head(
    context: &GitContext,
    shadow: &Path,
    symbolic_head: &SymbolicHead,
    base: &Base,
) -> Result<(), GitFailure> {
    match symbolic_head {
        SymbolicHead::Branch(reference) => {
            if let Base::Commit(oid) = base {
                run_git_checked(
                    context,
                    &shadow_request(
                        shadow,
                        shadow,
                        &[
                            OsString::from("update-ref"),
                            reference.as_os_str().to_os_string(),
                            OsString::from(oid),
                        ],
                    ),
                )?;
            }
            run_git_checked(
                context,
                &shadow_request(
                    shadow,
                    shadow,
                    &[
                        OsString::from("symbolic-ref"),
                        OsString::from("HEAD"),
                        reference.as_os_str().to_os_string(),
                    ],
                ),
            )?;
            return Ok(());
        }
        SymbolicHead::Detached => {
            let Base::Commit(oid) = base else {
                return Err(GitFailure(String::from(
                    "A detached HEAD has no unborn preparation base.",
                )));
            };
            run_git_checked(
                context,
                &shadow_request(
                    shadow,
                    shadow,
                    &["update-ref", "--no-deref", "HEAD", oid.as_str()],
                ),
            )?;
            return Ok(());
        }
    }
}

/// What:
///  Writes the shadow ref store:
///  the snapshot,
/// the symbolic refs,
/// the private target ref and `HEAD`.
/// Why:
///   The order matches the incumbent's:
///  symbolic refs come after their targets exist,
/// and `HEAD` comes last.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeShadowRefs({ gitPath, cwd, shadowPath, capture });
/// ```
pub fn write_shadow_refs(
    context: &GitContext,
    cwd: &Path,
    shadow: &Path,
    sources: &SnapshotSources,
    target_ref: &RefName,
    symbolic_head: &SymbolicHead,
    base: &Base,
) -> Result<(), GitFailure> {
    let refs: Vec<RefSnapshotEntry> = list_real_refs_from(context, cwd, sources)?;
    let files: bool = sources.ref_format == RefFormat::Files;
    match sources.ref_format {
        RefFormat::Files => {
            // Unsynced: nothing reads the throwaway shadow's refs after a crash on the files backend, so a torn or lost
            // `packed-refs` changes no recovery outcome (`binary_recovery_tearing_shadow_tests.rs`).
            write_private_file_unsynced(
                PathBuf::from(shadow).join("packed-refs").as_path(),
                format_packed_refs(&refs, target_ref).as_slice(),
            )
            .map_err(packed_refs_failure)?;
        }
        RefFormat::Reftable => {
            let mut lines: Vec<u8> = Vec::new();
            for entry in &refs {
                if !(entry.symref.is_empty() && entry.name.as_slice() != target_ref.bytes()) {
                    continue;
                }
                lines.extend_from_slice(b"create ");
                lines.extend_from_slice(entry.name.as_slice());
                lines.push(b' ');
                lines.extend_from_slice(entry.oid.as_bytes());
                lines.push(b'\n');
            }
            let mut request: GitRequest =
                shadow_request(shadow, shadow, &["update-ref", "--stdin"]);
            request.input = Some(lines);
            run_git_checked(context, &request)?;
        }
    }
    for entry in &refs {
        if entry.symref.is_empty() {
            continue;
        }
        // A symbolic ref is a file holding `ref: <target>`; the reftable backend keeps its refs in tables only Git writes.
        if files {
            write_loose_ref(
                shadow,
                &os_from_path_bytes(entry.name.as_slice()),
                symbolic_ref_value(entry.symref.as_slice()).as_slice(),
            )
            .map_err(ref_failure)?;
            continue;
        }
        run_git_checked(
            context,
            &shadow_request(
                shadow,
                shadow,
                &[
                    OsString::from("symbolic-ref"),
                    os_from_path_bytes(entry.name.as_slice()),
                    os_from_path_bytes(entry.symref.as_slice()),
                ],
            ),
        )?;
    }
    if files {
        return write_files_shadow_head(shadow, symbolic_head, base, &refs);
    }
    return write_shadow_head(context, shadow, symbolic_head, base);
}

/// Shadow ref controls stay out of the release executable.
#[cfg(test)]
#[path = "shadow_ref_write_tests.rs"]
mod tests;
