//! What:
//! The `mpm` commands a PATH lookup read,
//! printed in the order it read them with the reason it took or passed over each,
//! and the message for a PATH that holds no real `mpm`.
//! Why:
//! A message that sends a person to sort out their `mpm` commands has to show which ones exist:
//! a file without its execute bit,
//! a directory of that name and a link that leads nowhere need three different repairs,
//! and `command -v -a mpm` is refused by bash and by zsh,
//! so the shadow prints the list itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function describeMissingRealMpm(lookup: Lookup): string
//! ```

/// Imports the name the shadow answers to,
/// which every sentence here spells.
use crate::constants::SHADOWED_NAME;
/// Imports one `mpm` the lookup saw,
/// the lookup's whole answer,
/// and why it passed one over.
use crate::real_binary::{
    Candidate,
    Lookup,
    SkipReason,
};

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The line that introduces the `mpm` commands a lookup read,
/// and one line per candidate under it,
/// each with the reason the lookup took it or passed it over,
/// as a list of lines rather than as one text.
/// `path_variable_was_read` says whether there was a list to read,
/// and it is the only thing that changes when there was not.
/// Why:
/// Every message that tells a person to sort out their `mpm` commands must show which ones were seen:
/// a file without its execute bit and a directory of that name need different repairs,
/// and neither can be guessed from "no real `mpm` found".
/// A `PATH` that is not set holds neither files nor directories,
/// so the list says that instead of "none"
/// (issue 6803).
/// The lines come back as a list because the message they belong to is read as separate lines,
/// and a path inside one of them keeps its own line break escaped (issue 6882).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commandsOnPath(lookup: Lookup, pathVariableWasRead: boolean): string[]
/// ```
pub(super) fn commands_on_path(
    lookup: &Lookup,
    path_variable_was_read: bool,
) -> Vec<String> {
    let mut lines: Vec<String> = vec![format!(
        "  the `{SHADOWED_NAME}` commands this run found on PATH, in the order the lookup read them:"
    )];
    if !path_variable_was_read {
        lines.push("    none: PATH is not set, so no directory was read".to_string());
        // What: the list so far, which is the answer with no `PATH` to read.
        // Why: the caller reads one part per line, so the list itself is the answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return lines;
        // ```
        return lines;
    }
    if lookup.candidates.is_empty() {
        lines.push(format!(
            "    none: no directory on PATH holds a file named `{SHADOWED_NAME}`"
        ));
        // What: the list so far, which is the answer with no candidate anywhere on `PATH`.
        // Why: the caller reads one part per line, so the list itself is the answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return lines;
        // ```
        return lines;
    }
    for candidate in &lookup.candidates {
        lines.push(format!(
            "    {}: {}",
            shown_in_a_sentence(&candidate.path),
            candidate_note(candidate)
        ));
    }
    // What: one line for the introducing sentence and one for each `mpm` the lookup read.
    // Why: the message that carries them reads one part per line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lines;
    // ```
    return lines;
}

/// What:
/// What one candidate's line says about it:
/// that the lookup chose it,
/// or why it passed it over.
/// Why:
/// The chosen line has to be recognizable as the program the message already names,
/// and each skipped line has to carry its own repair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function candidateNote(candidate: Candidate): string
/// ```
fn candidate_note(candidate: &Candidate) -> String {
    return match &candidate.skipped_because {
        None => "chosen by the lookup".to_string(),
        Some(reason) => skipped_note(reason),
    };
}

/// What:
/// The words that name why the lookup passed one `mpm` over.
/// Why:
/// A person acts on the reason,
/// so it has to say what the file is rather than repeat that it was skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function skippedNote(reason: SkipReason): string
/// ```
fn skipped_note(reason: &SkipReason) -> String {
    return match reason {
        SkipReason::ThisShadow => "skipped: it is this shadow".to_string(),
        SkipReason::LauncherOfThisShadow => {
            "skipped: a launcher whose record names this shadow".to_string()
        }
        SkipReason::Shadow {
            identity,
        } => format!("skipped: a shadow ({identity})"),
        SkipReason::Directory => "skipped: a directory, not a program".to_string(),
        SkipReason::NoExecuteBit {
            mode,
        } => format!("skipped: a file with no execute bit (mode {mode:04o})"),
        SkipReason::BrokenLink {
            target,
        } => format!(
            "skipped: a symbolic link that leads to no file (it points at {})",
            shown_in_a_sentence(target)
        ),
        SkipReason::NotARegularFile => "skipped: not a regular file".to_string(),
    };
}

/// What:
/// The message for a lookup that found no real `mpm` at all:
/// every candidate it saw with the reason it was passed over,
/// and the remedy that fits what was found,
/// as one part per line.
/// `path_variable_was_read` says whether there was a `PATH` to look on at all,
/// so the opening sentence never names directories a run could not read.
/// Why:
/// The message used to say that `mpm` is not installed,
/// that every `mpm` is a shadow,
/// or that an install moved it
/// aside,
/// and a file without its execute bit is none of the three:
/// naming the file and its mode is the only sentence that leads to `chmod`.
/// A `PATH` that is not set is a fourth state:
/// the list the sentence would talk about was never there (issue 6803).
/// Each part is a line of its own because a person reads them apart,
/// and a path inside one of them keeps its own line break escaped (issue 6882).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function describeMissingRealMpm(lookup: Lookup, pathVariableWasRead: boolean): string[]
/// ```
pub fn describe_missing_real_mpm(
    lookup: &Lookup,
    path_variable_was_read: bool,
) -> Vec<String> {
    let opening: String = if !path_variable_was_read {
        format!(
            "mpm-shadow: no real {SHADOWED_NAME} was looked for: PATH is not set, so there is no list of directories to look on, and this shadow keeps no default path of its own"
        )
    } else if lookup.candidates.is_empty() {
        format!(
            "mpm-shadow: no real {SHADOWED_NAME} found on PATH: nothing named `{SHADOWED_NAME}` is in any directory on PATH"
        )
    } else {
        format!(
            "mpm-shadow: no real {SHADOWED_NAME} found on PATH: every `{SHADOWED_NAME}` the lookup saw was skipped, and the reason stands beside each"
        )
    };
    // What:     The whole message: the opening sentence, the commands the lookup read, and the remedy.
    // Why:      Each is a part of its own, in the order a person answers them: what happened, what was found, and
    //           what to do about it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [opening, ...commandsOnPath(lookup, pathVariableWasRead), `mpm-shadow: what to do: ${remedy}`];
    // ```
    let mut parts: Vec<String> = vec![opening];
    parts.extend(commands_on_path(lookup, path_variable_was_read));
    // What:     The remedy, which is the last part and the one a person acts on.
    // Why:      It is built from what the candidates are, so it is asked for here rather than passed in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // parts.push(`mpm-shadow: what to do: ${missingRemedy(lookup, pathVariableWasRead)}`);
    // ```
    let remedy: String = missing_remedy(lookup, path_variable_was_read);
    parts.push(format!("mpm-shadow: what to do: {remedy}"));
    // What:     The parts as one line each.
    // Why:      A part is what a person is meant to read as a unit, and a path inside one keeps its own break escaped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return parts;
    // ```
    return parts;
}

/// What:
/// The remedy for a lookup that found no real `mpm`,
/// built from what the candidates are;
/// with no `PATH` read at all,
/// it names setting the variable first.
/// Why:
/// A file that lost its execute bit is repaired by `chmod`,
/// a directory of that name by replacing or dropping it,
/// and a link that leads nowhere by pointing it somewhere;
/// only when none of those is there is installing the real `mpm` the whole answer,
/// and a variable that was never read is repaired before any directory is sorted out (issue 6803).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function missingRemedy(lookup: Lookup, pathVariableWasRead: boolean): string
/// ```
fn missing_remedy(
    lookup: &Lookup,
    path_variable_was_read: bool,
) -> String {
    if !path_variable_was_read {
        return format!(
            "set PATH to the directories that hold your programs, then run the command again; installing the real `{SHADOWED_NAME}` (this shadow starts it and never provides it) also ends this"
        );
    }
    let install: String = format!(
        "install the real `{SHADOWED_NAME}` (this shadow starts it and never provides it), or put its directory on PATH after this shadow's"
    );
    let mut steps: Vec<String> = Vec::new();
    for candidate in &lookup.candidates {
        let path: String = candidate.path.display().to_string();
        match &candidate.skipped_because {
            Some(SkipReason::NoExecuteBit {
                ..
            }) => {
                // What: the program's path inside the `chmod` command, as one word a shell reads back.
                // Why: the step is a command a person pastes, and `PATH` is the account's own: a folder holding a space
                //  would make `chmod +x` mark two files that are not there.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const quoted = quotedForAShell(candidate.path);
                // ```
                let quoted: String = crate::a_path_in_a_printed_line::quoted_for_a_shell(&candidate.path);
                steps.push(format!("make `{path}` runnable (`chmod +x {quoted}`)"));
            }
            Some(SkipReason::Directory) => steps.push(format!(
                "replace the directory `{path}` with the real `{SHADOWED_NAME}`, or take its directory off PATH"
            )),
            Some(SkipReason::BrokenLink {
                ..
            }) => steps.push(format!("point the link `{path}` at the real `{SHADOWED_NAME}`")),
            _ => {}
        }
    }
    if steps.is_empty() {
        return format!("{install}, then run the command again");
    }
    return format!(
        "{}, then run the command again. Installing the real `{SHADOWED_NAME}` (this shadow starts it and never provides it), or putting its directory on PATH after this shadow's, also ends this",
        steps.join("; ")
    );
}
