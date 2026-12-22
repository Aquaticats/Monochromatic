//! What:
//!  The repository inputs `planted-controls.ts` copies into its fresh disposable repository copy.
//!  The list holds the wrapper and verification snapshot entries plus the cli.fuzz manifest,
//!  lock,
//!  src,
//!  fuzz_targets and seed.
//! Why:
//!  Every plant edits a module inside that copy and runs nextest against the copied sidecar,
//!  so a missing input would make every plant unobservable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { copySnapshotEntries, wrapperSnapshotEntries } from '../../cli/bin/native-wrapper-snapshot.ts';
//! // const ownInputs = ['package/git-policy/cli.fuzz/Cargo.toml', ...];
//! ```

/// What:
///  `SnapshotEntry` is one source and destination path pair the copy consumes.
/// Why:
///  The wrapper snapshot builder and the own input builder return one entry list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SnapshotEntry = { readonly from: string; readonly to: string };
/// ```
use crate::fuzz_options_inputs::{
    FuzzInputsError,
    SnapshotEntry,
};
/// What:
///  `wrapper_snapshot_entries` lists every wrapper crate entry a shared snapshot copies.
/// Why:
///  A planted copy keeps the ordinary wrapper entries before adding the verification crates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { wrapperSnapshotEntries } from './native-wrapper-snapshot.ts';
/// ```
use crate::fuzz_options_snapshot::wrapper_snapshot_entries;
/// What:
///  `verification_snapshot_entries` lists every verification-reader crate entry a fuzz snapshot copies.
/// Why:
///  A planted copy needs the crates the fuzz sidecar compiles against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { verificationSnapshotEntries } from './fuzz-verification-inputs.ts';
/// ```
use crate::fuzz_verification_inputs::verification_snapshot_entries;
/// What:
///  `copy_tree` copies files,
///  folders and verbatim symlinks with typed failures.
/// Why:
///  The TypeScript snapshot copy keeps relative symlinks as links inside the copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cp } from 'node:fs/promises';
/// ```
use crate::fuzz_options_copy_entry::copy_tree;
/// What:
///  `Path` and `PathBuf` are borrowed and owned filesystem paths.
/// Why:
///  The entry builders accept borrowed repository and copy roots and return owned entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `OWN_INPUTS` lists the five cli.fuzz paths planted-controls copies itself.
/// Why:
///  The TypeScript `ownInputs` names the fuzz sidecar manifest,
///  lock,
///  sources,
///  targets and seed corpus in that order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ownInputs = [
///   'package/git-policy/cli.fuzz/Cargo.toml',
///   'package/git-policy/cli.fuzz/Cargo.lock',
///   'package/git-policy/cli.fuzz/src',
///   'package/git-policy/cli.fuzz/fuzz_targets',
///   'package/git-policy/cli.fuzz/seed',
/// ];
/// ```
pub const OWN_INPUTS: &[&str] = &[
    "package/git-policy/cli.fuzz/Cargo.toml",
    "package/git-policy/cli.fuzz/Cargo.lock",
    "package/git-policy/cli.fuzz/src",
    "package/git-policy/cli.fuzz/fuzz_targets",
    "package/git-policy/cli.fuzz/seed",
];

/// What:
///  `scratch_base` returns the cli.fuzz folder's gitignored scratch parent.
///  Its sibling `evidence_root` names the working directory's target verification folder.
/// Why:
///  The TypeScript creates its temporary copy and evidence folders under those two places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scratchBase = join(import.meta.dirname, '..', 'node_modules', '.monochromatic', 'git-policy-fuzz');
/// ```
pub fn scratch_base(repository: &Path) -> PathBuf {
    // What: Join the fixed parts under the repository's cli.fuzz package folder.
    // Why:  Scratch stays on the checkout's own filesystem, never `/tmp`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(repository, 'package', 'git-policy', 'cli.fuzz', 'node_modules', '.monochromatic', 'git-policy-fuzz');
    // ```
    return repository
        .join("package")
        .join("git-policy")
        .join("cli.fuzz")
        .join("node_modules")
        .join(".monochromatic")
        .join("git-policy-fuzz");
}

/// What:
///  `evidence_root` returns `target/verification` under the process working directory.
/// Why:
///  The TypeScript keeps each planted run's evidence under that folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const evidenceRoot = join(process.cwd(), 'target', 'verification');
/// ```
pub fn evidence_root(working_directory: &Path) -> PathBuf {
    // What: Join the two fixed target and verification names.
    // Why:  Every run writes its evidence beneath this one folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(workingDirectory, 'target', 'verification');
    // ```
    return working_directory.join("target").join("verification");
}

/// What:
///  `own_input_entries` maps every `OWN_INPUTS` path from the repository to the copy context.
/// Why:
///  The planted copy has the same repository-shaped layout as the source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ownInputs.map((input) => ({ from: join(repository, input), to: join(root, input) }));
/// ```
pub fn own_input_entries(
    repository: &Path,
    context: &Path,
) -> Vec<SnapshotEntry> {
    // What: `entries` collects one source and destination pair per own input.
    // Why:  The copy loop consumes this typed list beside the wrapper entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries: SnapshotEntry[] = [];
    // ```
    let mut entries: Vec<SnapshotEntry> = Vec::<SnapshotEntry>::new();
    for input in OWN_INPUTS {
        // What: `from` is the input path below the repository root.
        // Why:  The capture's source files live at that repository-relative path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const from = join(repository, input);
        // ```
        let from: PathBuf = repository.join(input);
        // What: `to` keeps the same relative path inside the disposable copy.
        // Why:  Cargo and the controls locate the sidecar by that layout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const to = join(context, input);
        // ```
        let to: PathBuf = context.join(input);
        // What: Push the typed source and destination pair.
        // Why:  The copy caller reads both fields.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // entries.push({ from, to });
        // ```
        entries.push(SnapshotEntry {
            from,
            to,
        });
    }
    // What: Return every own input entry in table order.
    // Why:  The copy order matches the captured list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return entries;
    // ```
    return entries;
}

/// What:
///  `failed_copy_count` copies every supplied entry and counts the ones whose copy failed.
/// Why:
///  Each copy batch attempts every entry before one refusal reports its failed count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function failedCopyCount(entries) {
///   let failed = 0;
///   for (const entry of entries) { try { cpSync(entry.from, entry.to, entry.options); } catch { failed += 1; } }
///   return failed;
/// }
/// ```
fn failed_copy_count(entries: &[SnapshotEntry]) -> usize {
    // What: `failed` counts entries whose copy failed.
    // Why:  Every entry is attempted before one refusal names the count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let failed = 0;
    // ```
    let mut failed: usize = 0;
    for entry in entries {
        // What: Copy one entry keeping relative symlinks verbatim.
        // Why:  The snapshot's `uses/` links must resolve inside the copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { await cp(entry.from, entry.to, { recursive: true, verbatimSymlinks: true }); }
        // catch { failed += 1; }
        // ```
        if copy_tree(&entry.from, &entry.to, true).is_err() {
            failed += 1;
        }
    }
    // What: Return how many entries failed to copy.
    // Why:  The caller turns the non-zero count into the typed snapshot refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return failed;
    // ```
    return failed;
}

/// What:
///  `copy_planted_inputs` copies the wrapper snapshot entries and five own inputs,
///  then the verification-reader snapshot entries,
///  into a fresh copy.
///  It counts every failed copy in each batch before refusing,
///  matching `copySnapshotEntries`.
/// Why:
///  The planted run must start from a complete repository-shaped copy,
///  while an older caller whose existing inputs are missing keeps the former refusal count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await copySnapshotEntries({
///   context: root,
///   entries: [...wrapperSnapshotEntries({ context: root }), ...ownInputs.map(...)],
/// });
/// await copySnapshotEntries({ context: root, entries: verificationSnapshotEntries({ packageRoot, context: root }) });
/// ```
pub fn copy_planted_inputs(
    repository: &Path,
    context: &Path,
) -> Result<(), FuzzInputsError> {
    // What: `package_root` is the folder holding every wrapper and verification crate folder.
    // Why:  The entry builders resolve each crate path under package.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const packageRoot = resolve(repository, 'package');
    // ```
    let package_root: PathBuf = repository.join("package");
    // What: `entries` starts with the wrapper snapshot entries.
    // Why:  The captured entry order copies wrapper crates before the cli.fuzz inputs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = [...wrapperSnapshotEntries({ context }), ...];
    // ```
    let mut entries: Vec<SnapshotEntry> =
        wrapper_snapshot_entries(package_root.as_path(), context);
    // What: Append the five own input entries.
    // Why:  The planted sidecar needs its manifest, lock, source, targets and seed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // entries.push(...ownEntries);
    // ```
    entries.extend(own_input_entries(repository, context));
    // What: Count failed copies among the existing wrapper and own inputs.
    // Why:  An older caller with missing existing inputs keeps its former refusal count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failed = failedCopyCount(entries);
    // ```
    let existing_failed: usize = failed_copy_count(entries.as_slice());
    if existing_failed > 0 {
        // What: Return the typed snapshot refusal naming count and context.
        // Why:  The TypeScript copySnapshotEntries throws this same sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeVerificationError(`Copying ${failed} snapshot entries into ${context} failed.`);
        // ```
        return Err(FuzzInputsError::SnapshotEntriesFailed {
            count: existing_failed,
            context: context.to_path_buf(),
        });
    }
    // What: `verification_entries` lists the verification-reader crate entries.
    // Why:  The planted build compiles those crates and their compile-time assets too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const verificationEntries = verificationSnapshotEntries({ packageRoot, context });
    // ```
    let verification_entries: Vec<SnapshotEntry> =
        verification_snapshot_entries(package_root.as_path(), context);
    // What: Count failed copies among the verification-reader entries.
    // Why:  Every missing verification crate or asset becomes the same typed refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const verificationFailed = failedCopyCount(verificationEntries);
    // ```
    let verification_failed: usize = failed_copy_count(verification_entries.as_slice());
    if verification_failed > 0 {
        // What: Return the typed snapshot refusal naming the verification failure count.
        // Why:  A missing verification crate or compile asset must refuse rather than build later.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeVerificationError(`Copying ${verificationFailed} snapshot entries into ${context} failed.`);
        // ```
        return Err(FuzzInputsError::SnapshotEntriesFailed {
            count: verification_failed,
            context: context.to_path_buf(),
        });
    }
    // What: Return success after every entry copied.
    // Why:  The caller can start baseline controls on a complete copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}
