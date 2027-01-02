//! What:
//!  The bounded formatter run over every Rust file a move wrote.
//! Why:
//!  The formatter is injected so fixtures use a native stand-in,
//!  the file list is selected in the TypeScript order from moved,
//!  rewritten and planned text paths ending in `.rs` and not removed,
//!  and every selected file's before text is recorded before the formatter runs.
//!  Captured from `native-source-folder-move-formatting-the-rust-files-a-move-wrote.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // formatRewrittenRust({ options, edition, plan, undo });
//! ```

/// Import the shared program supervisor for the production formatter.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
/// Import the shared host program deadline.
use git_policy_rented_try::rented_commit_git_query::GIT_DEADLINE_MILLISECONDS;
/// Import the shared failure type.
use crate::source_move_apply_error::SourceMoveApplyError;
/// Import the narrow apply plan.
use crate::source_move_apply_plan_types::ApplyPlan;
/// Import the process failure and its text helpers.
use crate::source_move_apply_process_error::{
    ProcessFailure,
    exit_code_of,
    printed_tail_of,
};
/// Import the current-text reader.
use crate::source_move_apply_texts::text_or_nothing;
/// Import the undo log record.
use crate::source_move_apply_undo_log::UndoLog;
/// Import the program builder for the production formatter.
use std::process::Command;
/// Import owned and borrowed path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the duration ceiling type.
use std::time::Duration;
/// Import the sorted set used to deduplicate selected files.
use std::collections::BTreeSet;

/// What:
///  `FormatRequest` is the crate root,
///  edition and selected relative Rust files.
///  Its sibling a bare word list would lose the working folder and edition.
/// Why:
///  A formatter stand-in records these exact values and the command refusal names them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FormatRequest = { crateRoot: string; edition: string; files: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatRequest {
    /// The crate root where the formatter runs and resolves relative files.
    pub crate_root: PathBuf,
    /// The Rust edition string passed to the formatter.
    pub edition: String,
    /// The selected relative Rust file paths in sorted order.
    pub files: Vec<String>,
}

/// What:
///  `RustFormatter` runs the formatter over one request.
///  Its siblings are the production process formatter and a scripted stand-in.
/// Why:
///  No test runs real `rustfmt`,
///  and a caller can supply its own bounded formatter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface RustFormatter { format(request: FormatRequest): Promise<void> }
/// ```
pub trait RustFormatter {
    /// Format the selected files and answer success or the captured failure.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// format(request: FormatRequest): Promise<void>;
    /// ```
    fn format(
        &self,
        request: &FormatRequest,
    ) -> Result<(), ProcessFailure>;
}

/// What:
///  `PlainRustFormatter` starts `rustfmt` through the shared bounded supervisor.
///  Its sibling a direct process start would block with no ceiling and skip shared capture.
/// Why:
///  Production formats the selected files with the crate root as working folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// execFile('rustfmt', ['--edition', edition, '--config', 'skip_children=true', ...absolute], { cwd: crateRoot });
/// ```
pub struct PlainRustFormatter;

/// What:
///  `impl RustFormatter for PlainRustFormatter` makes the real `rustfmt` runner usable behind the trait object.
/// Why:
///  the apply step takes a `&mut dyn RustFormatter`,
///  so production passes this and a test passes a recorded one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PlainRustFormatter implements RustFormatter { ... }
/// ```
impl RustFormatter for PlainRustFormatter {
    /// What:
    ///  `format` builds the formatter command and maps its status and streams.
    /// Why:
    ///  A nonzero status becomes the captured failure the refusal prints.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await execFileAsync('rustfmt', ['--edition', edition, '--config', 'skip_children=true', ...files], { cwd: crateRoot });
    /// ```
    fn format(
        &self,
        request: &FormatRequest,
    ) -> Result<(), ProcessFailure> {
        // What: The formatter command builder.
        // Why: The shared runner starts it with bounded output capture and a ceiling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = new Command('rustfmt'); child.arg('--edition').arg(edition)...;
        // ```
        let mut child: Command = Command::new("rustfmt");
        child.arg("--edition");
        child.arg(request.edition.as_str());
        child.arg("--config");
        child.arg("skip_children=true");
        for file in &request.files {
            child.arg(request.crate_root.join(file.as_str()).as_os_str());
        }
        child.current_dir(request.crate_root.as_path());
        // What: The bounded formatter result.
        // Why: A nonzero status or failed start returns the captured failure record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const output = await runBounded(child, deadline);
        // ```
        let ceiling: Duration = Duration::from_millis(GIT_DEADLINE_MILLISECONDS);
        match output_of_within_bound(&mut child, ceiling) {
            Ok(output) => {
                if output.status.success() {
                    return Ok(());
                }
                return Err(ProcessFailure {
                    exit_code: output.status.code(),
                    stdout: Some(String::from_utf8_lossy(output.stdout.as_slice()).into_owned()),
                    stderr: Some(String::from_utf8_lossy(output.stderr.as_slice()).into_owned()),
                });
            }
            Err(_) => return Err(ProcessFailure::default()),
        }
    }
}

/// What:
///  `selected_rust_files` lists the moved,
///  rewritten and planned text paths to format.
///  Its sibling formatting every crate file would rewrite files the move never touched.
/// Why:
///  Only files this move wrote are formatted,
///  in sorted order and never a removed path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...new Set([...moved.to, ...rewritten.path, ...texts.keys()])].filter(.rs).filter(not removed).toSorted();
/// ```
pub fn selected_rust_files(plan: &ApplyPlan) -> Vec<String> {
    // What: Candidate paths in first-seen order without repeats.
    // Why: The TypeScript builds a Set from moved ends, rewritten paths and text keys.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unique = [...new Set(candidates)];
    // ```
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut candidates: Vec<String> = Vec::new();
    for moved in &plan.moved {
        if seen.insert(moved.to.clone()) {
            candidates.push(moved.to.clone());
        }
    }
    for rewritten in &plan.rewritten {
        if seen.insert(rewritten.path.clone()) {
            candidates.push(rewritten.path.clone());
        }
    }
    for text in &plan.texts {
        if seen.insert(text.path.clone()) {
            candidates.push(text.path.clone());
        }
    }
    // What: Only Rust files whose path the plan does not remove.
    // Why: The formatter refuses a path that no longer stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // candidates.filter(path => path.endsWith('.rs')).filter(path => !plan.removed.includes(path)).sort();
    // ```
    let mut files: Vec<String> = candidates
        .into_iter()
        .filter(|path| return path.ends_with(".rs"))
        .filter(|path| return !plan.removed.contains(path))
        .collect();
    files.sort();
    return files;
}

/// What:
///  `format_rewritten_rust` records before text of every selected file and runs the formatter.
///  Its sibling returning before recording undo would lose a file a failing formatter changed.
/// Why:
///  A stop after a formatter failure puts every selected file back to its before text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// formatRewrittenRust({ options, edition, plan, undo });
/// ```
pub fn format_rewritten_rust(
    crate_root: &Path,
    edition: &str,
    plan: &ApplyPlan,
    undo: &mut UndoLog,
    formatter: &dyn RustFormatter,
) -> Result<Vec<String>, SourceMoveApplyError> {
    let files: Vec<String> = selected_rust_files(plan);
    if files.is_empty() {
        return Ok(files);
    }
    for relative in &files {
        // What: The selected file's absolute path.
        // Why: Its current text is recorded before the formatter may change it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const before = await textOrNothing({ path: join(crateRoot, path) });
        // ```
        let full: PathBuf = crate_root.join(relative.as_str());
        let before: Option<String> = text_or_nothing(full.as_path())?;
        undo.write(relative.clone(), before);
    }
    // What: The command sentence a refusal names.
    // Why: It spells the edition, config and relative selected files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // `rustfmt --edition ${edition} --config skip_children=true ${files.join(' ')}`;
    // ```
    let command: String = format!(
        "rustfmt --edition {edition} --config skip_children=true {}",
        files.join(" ")
    );
    let request: FormatRequest = FormatRequest {
        crate_root: crate_root.to_path_buf(),
        edition: edition.to_string(),
        files: files.clone(),
    };
    match formatter.format(&request) {
        Ok(()) => return Ok(files),
        Err(failure) => {
            return Err(SourceMoveApplyError::refusal(format!(
                "the formatter '{command}' exited {} after the move wrote its files and before the check command:\n{}",
                exit_code_of(&failure),
                printed_tail_of(&failure)
            )));
        }
    }
}
