//! What:
//! The control that takes its sites from the source:
//! every backticked command in this crate's own code is found by reading `src`,
//! and each one must be a site this file lists with the reason its scope is the right one.
//! Why:
//! The other controls in this folder hold one printed site each,
//! and until this one existed they were a list somebody made by hand:
//! a sentence nobody listed escaped them,
//! which is how five machine-wide sentences still told a person to run `mpm-shadow install`
//! or `mpm install` in the tree,
//! and that command pasted outside a checkout exits 2
//! (`no toolchain.plan.jsonc in <dir> or any parent directory; run mpm-shadow inside the repository,
//! set MONOCHROMATIC_WORKTREE_ROOT, or use --global`),
//! the second refusal issue 6402 reported
//! (M-2 of the second-pass read of `0.2.7-alpha.31`).
//! A sentence written through one of the two builders holds no command text in the source at all:
//! the command is built from the scope at run time,
//! so the sites that remain here are the ones that spell a command out,
//! and each has to say why that spelling is right in the run that prints it.
//! The scan reads whole lines and skips comment lines,
//! because a doc comment describes a command and is not printed:
//! every printed sentence in this crate writes its command inside backticks in a code string,
//! which is what both readers of printed text in this folder already rely on.
//! What it cannot see is part of its contract and is written here:
//! a command assembled from pieces that are not one literal,
//! a command whose two ends stand on different lines of a raw string,
//! a doc comment a `clap` derive would print as help,
//! and any text outside `src`.
//! The second list,
//! `CALLS`,
//! holds the calls of those same two builders that name a scope of their own rather than follow the run,
//! each with the reason that scope is the one the sentence around the call needs.
//! A call that writes the run's own scope needs no entry:
//! `the_command(scope, ...)`,
//! `the_command(scope.kind, ...)` and `the_command(ctx.scope.kind, ...)`
//! print the scope of the run that reached them by construction.
//! Every other call of `the_command` writes a `ScopeKind::` value,
//! and a call of `the_command_in_a_checkout` takes no scope at all,
//! because that builder prints a checkout's command under the name only a checkout's install links.
//! Such a call is right when it stands in the arm of its own scope and wrong when it does not,
//! so each one is listed with the arm it stands in and why that arm wants that scope.
//! One listed call is right for the other reason this crate's README allows:
//! the machine-wide arm of the old-copy sentence names a checkout's install,
//! which the words "inside a checkout" beside it say,
//! and which no machine-wide command can do.
//! What this list cannot see is written beside it too:
//! it reads calls of the two builders by name,
//! so a helper that builds a command's text out of its own `match` on a scope (`older_lock_message_for`)
//! is the first list's business and not this one's,
//! and a `)` inside a string argument would end a call early.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // printed_remedy/every_command_the_source_prints_is_a_listed_site.test.ts
//! const found = commandsIn(readSourceTree('src'));   // [{file, line, command}]
//! expect(withoutListed(found)).toEqual([]);          // a new sentence fails by file and line
//! expect(staleEntries(found, LISTED)).toEqual([]);   // a site that lost its command fails too
//! const calls = callsIn(readSourceTree('src'));      // [{file, line, builder, firstArgument, call}]
//! expect(withoutAListedCall(calls, CALLS)).toEqual([]);  // a fixed scope nobody reasoned about fails too
//! expect(staleCalls(calls, CALLS)).toEqual([]);          // and a listed call that moved or lost its reason
//! ```

use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use mpm_shadow::toolchain::the_command_a_remedy_prints::{
    PROGRAM_NAME,
    TREE_PROGRAM_NAME,
};

/// The names a printed command starts with:
/// the program a machine-wide install links,
/// and the name a checkout's own install links.
/// Both are read from the builders' own constants,
/// so a program renamed there renames this scan with it.
const PROGRAM_NAMES: [&str; 2] = [PROGRAM_NAME, TREE_PROGRAM_NAME];

/// What:
/// One command the source spells out,
/// and why that spelling is the right one where it is printed.
/// Why:
/// The scan cannot decide whether a command's scope is right,
/// so the answer is written down once per site and read here,
/// and a site whose reason stops being true is a site this file has to be changed for.
struct ListedSite {
    /// The file the command is written in,
    /// relative to this crate.
    file: &'static str,
    /// The command exactly as the source holds it between backticks.
    command: &'static str,
    /// How many times that file writes that command,
    /// so a second copy cannot hide behind the first.
    how_many: usize,
    /// Why a run that prints this command may spell it out here rather than build it from its scope.
    why: &'static str,
}

/// What:
/// Every site in this crate's own code that spells a command out,
/// with the reason its scope is right there.
/// Why:
/// A run whose printed command's scope is its own builds it through one of the two builders:
/// `the_command` or `the_command_in_a_checkout`.
/// so it needs no entry here;
/// what remains is a command whose scope is decided by the sentence's own subject,
/// and each of those says which subject that is.
const LISTED: &[ListedSite] = &[
    ListedSite {
        file: "cli.rs",
        command: "mpm i -g",
        how_many: 1,
        why: "the description of what `mpm` itself accepts, printed by `--help`: it names an invocation the shell it is \
              printed in has (a worktree puts `mpm` on `PATH`) and tells nobody to paste it as a repair",
    },
    ListedSite {
        file: "shadow_notice.rs",
        command: "mpm i -g",
        how_many: 1,
        why: "the `mpm --help` section says which spelling is which tool: `mpm i -g` and `mpm-shadow install --global`\n              are named as one command in two spellings, and the shadow's own section is read where `mpm` is on `PATH`",
    },
    ListedSite {
        file: "shadow_notice.rs",
        command: "mpm-shadow install --global",
        how_many: 1,
        why: "the same section names the machine-wide install, which carries the scope word it is being identified by",
    },
    ListedSite {
        file: "start_failure/cause_and_remedy.rs",
        command: "mpm install",
        how_many: 1,
        why: "the failure is a shadow found where the real `mpm` should run, which only a worktree's `PATH` puts there, and\n              the sentence names that tree as the place the record belongs to; the shim has read no scope and has none to name",
    },
    ListedSite {
        file: "toolchain/old_copy_places.rs",
        command: "mpm-shadow install",
        how_many: 1,
        why: "a machine-wide run tells the person to run the checkout's install inside a checkout, which is what the words \"inside\n              a checkout\" say; the command is the one that works there",
    },
    ListedSite {
        file: "toolchain/tool_env.rs",
        command: "mpm-shadow install --lockfile-only",
        how_many: 1,
        why: "the mise fragment is written only for a checkout (`Scope::mise_env_file` is `None` for the machine), so this\n              sentence is printed by a repository run only",
    },
    ListedSite {
        file: "toolchain/tool_env.rs",
        command: "mpm-shadow install",
        how_many: 1,
        why: "the same repository-only sentence's second command",
    },
    ListedSite {
        file: "toolchain/verb_grammar.rs",
        command: "mpm-shadow update <ids>",
        how_many: 1,
        why: "the `--help` text of `--frozen-lockfile`: it describes the refusal and is printed in both scopes, but it is\n              usage text rather than a repair, and the placeholder `<ids>` is not a paste",
    },
    ListedSite {
        file: "toolchain/cargo_installs/the_older_lock_sentence.rs",
        command: "mpm update {word}",
        how_many: 1,
        why: "the repository arm of a sentence whose two arms are the two scopes: this arm is chosen by `ScopeKind::Repo`",
    },
    ListedSite {
        file: "toolchain/cargo_installs/the_older_lock_sentence.rs",
        command: "mpm-shadow update -g {word}",
        how_many: 1,
        why: "the machine-wide arm of the same sentence, chosen by `ScopeKind::Global`, which is the one scope `-g` belongs to",
    },
    ListedSite {
        file: "toolchain/worktrees/the_machine_wide_lock_that_is_not_there.rs",
        command: "mpm-shadow install --global",
        how_many: 2,
        why: "both sentences are about the machine-wide lock's own absence, reachable only from a repository scope\n              (`Scope::other_scope_lock` is `None` for the machine), so the machine's install with `--global` is that scope's own",
    },
    // What: the two commands the round that built the cleanup pass's units prints, and the reason each spelling is
    //  the right one for the run that prints it.
    // Why: each is a note about this tool's own command, and each is printed where that spelling works:
    //  the two in the unit files are what systemd runs, in the scope the command was asked for.
    //  The refusal of a farm link that is not a file builds its command with `the_command`,
    //  so it names no site here and follows the scope of the run that prints it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // listed.push({ file: 'toolchain/the_units_that_start_the_pass.rs', command: 'mpm-shadow service-install', howMany: 2, why: '...' })
    // ```
    ListedSite {
        file: "toolchain/the_units_that_start_the_pass.rs",
        command: "mpm-shadow service-install",
        how_many: 2,
        why: "the two unit files' own header comments name the command that wrote them; a unit file is no line this tool\n              prints, and the command it names is the one a person runs in the scope the unit was written for",
    },
    ListedSite {
        file: "toolchain/the_units_that_start_the_pass.rs",
        command: "mpm-shadow prune --toolchain",
        how_many: 1,
        why: "the path unit's header names the pass it starts, and the checked-in unit itself carries the scope word its\n              own service does (`prune --global --toolchain` for the machine's pair)",
    },
];

/// What:
/// The name of the builder that takes the scope a command is printed for.
/// Why:
/// The scan finds calls by this name,
/// and a constant keeps the spelling here and the scan's reading of it one word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_COMMAND = 'the_command';
/// ```
const THE_COMMAND: &str = "the_command";

/// What:
/// The name of the builder that takes no scope,
/// because the command it prints is a checkout's,
/// under the name only a checkout's install links.
/// Why:
/// Its calls belong in the same list as the fixed-scope ones:
/// a call of it inside a machine-wide arm prints a command that arm may not print.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_COMMAND_IN_A_CHECKOUT = 'the_command_in_a_checkout';
/// ```
const THE_COMMAND_IN_A_CHECKOUT: &str = "the_command_in_a_checkout";

/// What:
/// The three ways a call writes the run's own scope:
/// the whole scope,
/// its kind,
/// and the kind of a scope held in a context.
/// Why:
/// These are the spellings that make a call follow the run by construction,
/// so a call that writes one of them needs no reason here and one that writes anything else does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_RUNS_OWN_SCOPE = ['scope', 'scope.kind', 'ctx.scope.kind'];
/// ```
const THE_RUNS_OWN_SCOPE: [&str; 3] = ["scope", "scope.kind", "ctx.scope.kind"];

/// What:
/// The fewest builder calls the scan must find before its silence about an unlisted one means anything.
/// Why:
/// The scan found 42 calls when this list was written
/// (39 of `the_command`,
/// of which four write a fixed scope,
/// and three of `the_command_in_a_checkout`),
/// so a walk that read none of them would fail here rather than pass quietly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AT_LEAST_THIS_MANY_CALLS = 40;
/// ```
const AT_LEAST_THIS_MANY_CALLS: usize = 40;

/// What:
/// One call of a builder that writes its scope as a fixed value,
/// and why that scope is the right one where the call stands.
/// Why:
/// A builder call prints no command text in the source,
/// so the scan above cannot see it at all,
/// and a call whose fixed scope disagrees with the arm around it is exactly what the README's exception is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListedCall = { file: string; call: string; howMany: number; why: string };
/// ```
struct ListedCall {
    /// What:
    /// The file the call stands in,
    /// relative to this crate.
    /// Why:
    /// The same call may stand in two files,
    /// and the reason is about the arm it stands in and not about the call's words alone.
    file: &'static str,
    /// What:
    /// The call exactly as the source holds it,
    /// every run of spaces between its words read as one.
    /// Why:
    /// A call's words are what the source says,
    /// so an edited call has to come back here rather than hide behind a prefix that still matches.
    call: &'static str,
    /// How many times that file writes that call.
    how_many: usize,
    /// What:
    /// Why the scope this call writes is the one the sentence around it needs.
    /// Why:
    /// The scan cannot decide that,
    /// and a reason that stops being true is a reason this file has to be changed for.
    why: &'static str,
}

/// What:
/// Every call of the two builders that names a scope of its own rather than following the run:
/// the four that write a `ScopeKind::` value,
/// and the three of the checkout's builder,
/// whose scope is a checkout by construction.
/// Each says why its scope is the right one where it stands.
/// Why:
/// Six of these calls stand in the arm of their own scope,
/// and one,
/// the machine-wide arm of the old-copy sentence,
/// names a checkout's install on purpose:
/// a machine-wide install searches no checkout and keeps the copy,
/// so the run that removes it is a checkout's,
/// which is the exception the README's "The scope word of a printed command" states.
const CALLS: &[ListedCall] = &[
    ListedCall {
        file: "toolchain/commands/the_retirement_of_an_earlier_pair.rs",
        call: "the_command(ScopeKind::Global, \"service-install\", \"\")",
        how_many: 1,
        why: "the retirement of a pair a checkout's install finds watched the machine-wide store, so the command that\n              starts that store's pass again is that store's own, which carries `-g` and works from anywhere",
    },
    ListedCall {
        file: "toolchain/commands/the_retirement_of_an_earlier_pair.rs",
        call: "the_command(ScopeKind::Repo, \"service-install\", \"\")",
        how_many: 1,
        why: "the retirement of a pair a machine-wide install finds watched a checkout's store, so the command that\n              starts that store's pass again is that checkout's own, and the words \"inside that checkout\" beside it\n              say where it runs",
    },
    ListedCall {
        file: "toolchain/old_copies/why_the_copy_stays.rs",
        call: "the_command_in_a_checkout(\"update\", &asked)",
        how_many: 1,
        why: "the checkout arm of the old-copy sentence, chosen by `ScopeKind::Repo`, so the checkout's own name with no\n              scope word is that arm's own",
    },
    ListedCall {
        file: "toolchain/old_copies/why_the_copy_stays.rs",
        call: "the_command_in_a_checkout(\"install\", \"\")",
        how_many: 1,
        why: "the same checkout arm's second command, and the run that removes a copy there",
    },
    ListedCall {
        file: "toolchain/old_copies/why_the_copy_stays.rs",
        call: "the_command(ScopeKind::Global, \"update\", &asked)",
        how_many: 1,
        why: "the machine-wide arm of the old-copy sentence, chosen by `ScopeKind::Global`, whose command carries `-g`",
    },
    ListedCall {
        file: "toolchain/old_copies/why_the_copy_stays.rs",
        call: "the_command(ScopeKind::Global, \"install\", \"\")",
        how_many: 1,
        why: "the same machine-wide arm's second command, which moves the machine's lock",
    },
    ListedCall {
        file: "toolchain/old_copies/why_the_copy_stays.rs",
        call: "the_command(ScopeKind::Repo, \"install\", \"\")",
        how_many: 1,
        why: "the one call here whose scope is not its arm's: the machine-wide arm's third command is a checkout's\n              install, which the words \"inside a checkout\" beside it say, because a machine-wide install searches no\n              checkout and keeps the copy (the README's stated exception)",
    },
    ListedCall {
        file: "toolchain/launcher_current_link.rs",
        call: "the_command_in_a_checkout(\"install\", \"\")",
        how_many: 1,
        why: "`repair_command`'s repository arm, chosen by `ScopeKind::Repo`: a tree's links are made by the install its\n              own `PATH` holds",
    },
    ListedCall {
        file: "toolchain/launcher_current_link.rs",
        call: "the_command(ScopeKind::Global, \"install\", \"\")",
        how_many: 1,
        why: "`repair_command`'s machine arm, chosen by `ScopeKind::Global`: the machine's links are made by the\n              machine-wide install",
    },
];

/// What:
/// One command the scan found:
/// the file it stands in,
/// the line it stands on,
/// and the command itself.
/// Why:
/// A failure has to name where to look,
/// and a line is what a person opens the file at.
#[derive(Debug, Eq, PartialEq, Ord, PartialOrd)]
struct Found {
    file: String,
    line: usize,
    command: String,
}

/// What:
/// Every `.rs` file under `directory` that ships in the binary,
/// in a stable order,
/// with the number of test modules it skipped.
/// Why:
/// The scan has to read the whole crate and say so,
/// and a walk that silently read one file would report a clean source it never looked at;
/// a file named `*_tests.rs` is a test module this crate includes under `#[cfg(test)]`
/// (every one of them is mounted that way),
/// so nothing in it is printed by a shipped run and its literals are expectations of a sentence and not sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sourceFiles(directory: string): { shipped: string[]; skippedTestModules: number }
/// ```
fn source_files(directory: &Path) -> (Vec<PathBuf>, usize) {
    let mut found: Vec<PathBuf> = Vec::new();
    let mut skipped: usize = 0;
    let entries: fs::ReadDir = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) => panic!("cannot read {}: {error}", directory.display()),
    };
    for entry in entries.flatten() {
        let path: PathBuf = entry.path();
        if path.is_dir() {
            let (mut below, below_skipped): (Vec<PathBuf>, usize) = source_files(&path);
            found.append(&mut below);
            skipped += below_skipped;
            continue;
        }
        if path
            .extension()
            .is_none_or(|extension| return extension != "rs")
        {
            continue;
        }
        let name: String = path
            .file_name()
            .expect("a file name")
            .to_string_lossy()
            .to_string();
        if name.ends_with("_tests.rs") {
            skipped += 1;
            continue;
        }
        found.push(path);
    }
    found.sort();
    return (found, skipped);
}

/// What:
/// The command a backticked span holds,
/// or nothing when the span is not a command.
/// Why:
/// A span is a command when it starts with one of the program names
/// and the word after it begins with a letter:
/// the program alone is prose about the program,
/// and a program followed by `--help` is prose about its options.
/// Neither of the two is something a person pastes.
/// A verb written as a placeholder does count,
/// whether it is `{verb}` or `{}`,
/// because a command whose verb is chosen at run time is exactly the case this rule is about.
fn command_in_span(span: &str) -> Option<String> {
    // What: the span's words with every run of spaces between them read as one.
    // Why: a command whose words are written on two source lines joins with the space each line ended in,
    //  and the command a person pastes has one space there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = span.split(/\s+/).filter(Boolean).join(' ');
    // ```
    let words: Vec<&str> = span.split_whitespace().collect();
    let normalized: String = words.join(" ");
    for program in PROGRAM_NAMES {
        let Some(after_the_program) = normalized.strip_prefix(program) else {
            continue;
        };
        // What: that same text with the space between the program and the verb taken off.
        // Why: a program name glued to the next word is another program, so the space is what makes a span a command.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const afterTheSpace = afterTheProgram.startsWith(' ') ? afterTheProgram.slice(1) : undefined;
        // ```
        let Some(after_the_space) = after_the_program.strip_prefix(' ') else {
            continue;
        };
        if !after_the_space
            .starts_with(|first: char| return first.is_ascii_alphabetic() || first == '{')
        {
            continue;
        }
        return Some(normalized.clone());
    }
    return None;
}

/// What:
/// The lines of this text with each string continuation joined to the line it continues,
/// each with the line number of its first line.
/// Why:
/// A command's words may be written on two source lines inside one string literal
/// (`\` at the end of a line continues it),
/// and a scan that read one line at a time would miss such a command,
/// which is the escape an author of a new sentence could fall into without meaning to
/// (`the_machine_wide_lock_that_is_not_there.rs` writes one this way).
fn joined_lines(text: &str) -> Vec<(usize, String)> {
    let mut joined: Vec<(usize, String)> = Vec::new();
    let mut current: Option<(usize, String)> = None;
    for (index, line) in text.lines().enumerate() {
        let number: usize = index + 1;
        let continues: bool = line.trim_end().ends_with('\\');
        // What: this line with the mark that says it continues on the next one taken off.
        // Why: the mark is the compiler's, not the text's, so a command that spans two lines reads as one command.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const words = line.trimEnd().replace(/\\$/, '');
        // ```
        let words: &str = line.trim_end().trim_end_matches('\\');
        let piece: (usize, String) = match current.take() {
            Some((start, mut held)) => {
                held.push(' ');
                held.push_str(words.trim_start());
                (start, held)
            }
            None => (number, words.to_string()),
        };
        if continues {
            current = Some(piece);
            continue;
        }
        joined.push(piece);
    }
    if let Some(piece) = current {
        joined.push(piece);
    }
    return joined;
}

/// What:
/// Every command written in this text,
/// with the line each one starts on,
/// skipping lines that are comments.
/// Why:
/// A doc comment or a plain comment describes a command and is not printed by the tool,
/// and every printed sentence in this crate writes its command inside backticks.
fn commands_in(text: &str) -> Vec<(usize, String)> {
    let mut found: Vec<(usize, String)> = Vec::new();
    for (number, line) in joined_lines(text) {
        if line.trim_start().starts_with("//") {
            continue;
        }
        let mut rest: &str = &line;
        while let Some(open) = rest.find('`') {
            let after_open: &str = &rest[open + 1..];
            let Some(close) = after_open.find('`') else {
                break;
            };
            let span: &str = &after_open[..close];
            if let Some(command) = command_in_span(span) {
                found.push((number, command));
            }
            rest = &after_open[close + 1..];
        }
    }
    return found;
}

/// What:
/// Every command this crate's own code spells out,
/// with the file relative to the crate's root.
/// Why:
/// One function over a folder is what both the control and its own sample read,
/// so the sample proves the reader this control runs.
fn commands_in_the_source(root: &Path) -> Vec<Found> {
    let mut found: Vec<Found> = Vec::new();
    let (files, _skipped): (Vec<PathBuf>, usize) = source_files(root);
    for path in files {
        let text: String = fs::read_to_string(&path).expect("read a source file");
        let relative: String = path
            .strip_prefix(root)
            .expect("a file under the root")
            .display()
            .to_string();
        for (line, command) in commands_in(&text) {
            found.push(Found {
                file: relative.clone(),
                line,
                command,
            });
        }
    }
    return found;
}

/// What:
/// The control that a sample source text holding a new sentence of the shape this rule is about is reported by file
/// and line,
/// and that a comment line is not.
/// Why:
/// A scan that found nothing would pass the control below for ever,
/// so the reader is shown to see a sentence before its silence is worth anything.
#[test]
fn the_scan_reports_a_new_sentence_and_skips_a_comment() {
    let sample: &str = r#"
        //! A doc comment naming `mpm-shadow update` is not a printed sentence.
        // A plain comment naming `mpm install` is not one either.
        fn a_sentence() -> String {
            return "run `mpm-shadow install` in the tree".to_string();
        }
        fn a_sentence_split_over_two_lines() -> String {
            return "run `mpm-shadow \
                 install` in the tree".to_string();
        }
        fn a_sentence_whose_verb_is_chosen_at_run_time(verb: &str) -> String {
            return format!("run `mpm-shadow {verb}` now");
        }
        fn prose_about_the_program() -> &'static str {
            return "mpm-shadow cannot tell which process changed it, and `mpm-shadow --help` describes the verbs";
        }
    "#;
    let found: Vec<(usize, String)> = commands_in(sample);

    assert_eq!(
        found,
        vec![
            (5, "mpm-shadow install".to_string()),
            (8, "mpm-shadow install".to_string()),
            (12, "mpm-shadow {verb}".to_string()),
        ],
        "the scan reports the commands the sample prints, the one a line continuation splits, the one whose verb is \
         chosen at run time if its verb is a placeholder, and neither comment"
    );
}

/// What:
/// The control that every command this crate's own code spells out is a site listed above,
/// and that every site listed above is still there.
/// Why:
/// A sentence added without a reason is the defect this file exists for,
/// and an entry left behind for a sentence that moved sends a reader to a line that holds nothing.
#[test]
fn every_command_the_source_prints_is_a_listed_site() {
    let root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let found: Vec<Found> = commands_in_the_source(&root);

    // What: how many files the walk read, so a scan over an empty folder cannot pass as a clean source.
    // Why: this crate's `src` holds hundreds of files, and a walker that read none of them would report no site.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(sourceFiles(root).shipped.length).toBeGreaterThan(100);
    // ```
    let (files, skipped): (Vec<PathBuf>, usize) = source_files(&root);
    let file_count: usize = files.len();
    assert!(
        file_count > 100,
        "the scan read {file_count} files, which cannot be this crate's source"
    );
    // What: that the test-module skip is not an empty promise: this crate has many of them.
    // Why: a rule that skipped nothing would silently start scanning expectations of sentences as if they were ones.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(sourceFiles(root).skippedTestModules).toBeGreaterThan(10);
    // ```
    assert!(
        skipped > 10,
        "the scan skipped {skipped} test modules, which cannot be this crate's tests"
    );

    let mut unlisted: Vec<String> = Vec::new();
    for one in &found {
        let listed: bool = LISTED
            .iter()
            .any(|site| return site.file == one.file && site.command == one.command);
        if !listed {
            unlisted.push(format!(
                "{}:{}: `{}` is printed by the source and is in no list of sites",
                one.file, one.line, one.command
            ));
        }
    }
    assert!(
        unlisted.is_empty(),
        "a command the tool prints has to name the scope of the run that prints it, so either it is built from that \
         scope (`the_command` or `the_command_in_a_checkout`) or it is listed with the reason its own spelling is \
         right:\n{}",
        unlisted.join("\n")
    );

    let mut stale: Vec<String> = Vec::new();
    for site in LISTED {
        let counted: usize = found
            .iter()
            .filter(|one| return one.file == site.file && one.command == site.command)
            .count();
        if counted != site.how_many {
            stale.push(format!(
                "{}: `{}` stands {counted} times in the source and the list says {}",
                site.file, site.command, site.how_many
            ));
        }
        assert!(
            !site.why.trim().is_empty(),
            "{}: `{}` is listed with no reason",
            site.file,
            site.command
        );
    }
    assert!(stale.is_empty(), "{}", stale.join("\n"));
}

/// What:
/// One call of either builder that the scan found:
/// the file it stands in,
/// the line it starts on,
/// the builder it calls,
/// the first argument as the source writes it,
/// and the whole call.
/// Why:
/// A failure has to name where to look and which call it is,
/// and the whole call is what the list keys on,
/// so an edited call fails rather than matching a prefix of itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FoundCall = { file: string; line: number; builder: string; firstArgument: string; call: string };
/// ```
#[derive(Debug, Eq, PartialEq)]
struct FoundCall {
    /// The file the call stands in,
    /// relative to this crate.
    file: String,
    /// The line the call starts on,
    /// counted from one.
    line: usize,
    /// The builder the call names:
    /// `the_command` or `the_command_in_a_checkout`.
    builder: String,
    /// The first argument,
    /// with its words separated by one space each.
    first_argument: String,
    /// The whole call,
    /// from the builder's name to its closing parenthesis,
    /// with one space between words.
    call: String,
}

/// What:
/// The text with every run of spaces,
/// tabs and newlines read as one space,
/// and with no space at either end.
/// Why:
/// A call the source writes over two lines and a call the list writes on one are the same call,
/// and comparing them as they stand would fail on the layout rather than on the words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function oneLine(text: string): string {
///   return text.split(/\s+/).filter(Boolean).join(' ');
/// }
/// ```
fn one_line(text: &str) -> String {
    // What: the words of the text, each run of whitespace between them gone.
    // Why: `join` puts exactly one space back, which is the shape a listed call is written in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = text.split(/\s+/).filter(Boolean);
    // ```
    let words: Vec<&str> = text.split_whitespace().collect();
    // What: the words joined with one space each, which is the text under test.
    // Why: this is the file's tail value, and it is what a list entry is compared with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return words.join(' ');
    // ```
    return words.join(" ");
}

/// What:
/// The builder a text starts with and calls,
/// or nothing when the text starts with neither name followed by `(`.
/// Why:
/// `the_command_in_a_checkout` begins with `the_command`,
/// so the longer name is tried first and a match that is not followed by `(` is no call at all
/// (`the_command_a_remedy_prints` is a module path,
/// not a builder).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function builderAt(rest: string): string | undefined {
///   for (const name of [THE_COMMAND_IN_A_CHECKOUT, THE_COMMAND]) {
///     if (rest.startsWith(name) && rest[name.length] === '(') return name;
///   }
///   return undefined;
/// }
/// ```
fn builder_at(rest: &str) -> Option<&'static str> {
    for name in [THE_COMMAND_IN_A_CHECKOUT, THE_COMMAND] {
        // What: the text after this name, when the text starts with the name and a parenthesis.
        // Why: a name followed by anything else is prose about the builder or another item of the crate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const after = rest.startsWith(name) ? rest.slice(name.length) : undefined;
        // ```
        if let Some(after) = rest.strip_prefix(name)
            && after.starts_with('(')
        {
            // What: the name, which is the builder this call names.
            // Why: the caller keys a listed call on it, and the two builders differ in what they take.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return name;
            // ```
            return Some(name);
        }
    }
    return None;
}

/// What:
/// The first argument of a call's arguments,
/// as text,
/// which is everything before the first comma outside any parentheses.
/// Why:
/// That argument is the scope for `the_command` and the verb for `the_command_in_a_checkout`,
/// and it is what decides whether a call writes the run's own scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstArgument(argumentsText: string): string
/// ```
fn first_argument(arguments_text: &str) -> &str {
    // What: how many parentheses are open at the place being read.
    // Why: a comma inside a nested call is not the one that ends the first argument.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let depth = 0;
    // ```
    let mut depth: usize = 0;
    for (offset, character) in arguments_text.char_indices() {
        if character == '(' {
            depth += 1;
            continue;
        }
        if character == ')' {
            depth -= 1;
            continue;
        }
        if character == ',' && depth == 0 {
            // What: the text before the comma, which is the first argument.
            // Why: this is the file's tail value, and the caller compares it with the run's own scope spellings.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return argumentsText.slice(0, offset);
            // ```
            return &arguments_text[..offset];
        }
    }
    // What: the whole argument text, when the call takes one argument and no comma.
    // Why: this is the file's tail value, and one argument is the first one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return argumentsText;
    // ```
    return arguments_text;
}

/// What:
/// Every call of the two builders in this text,
/// with the line each one starts on,
/// skipping a call inside a comment and the builders' own declarations.
/// Why:
/// A doc comment describes a call and is not one,
/// and the declaration of `the_command` is followed by a parenthesis too,
/// so both would otherwise be listed as calls the tool makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function callsIn(text: string): FoundCall[]
/// ```
fn calls_in(text: &str) -> Vec<FoundCall> {
    let mut found: Vec<FoundCall> = Vec::new();
    // What: every place either builder's name starts, once each even where the two names overlap.
    // Why: the two names share a prefix, so one call is found twice and must not be reported twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const starts = [...new Set([...text.matchAll(/the_command(_in_a_checkout)?/g)].map((m) => m.index))];
    // ```
    let mut starts: Vec<usize> = Vec::new();
    for name in [THE_COMMAND_IN_A_CHECKOUT, THE_COMMAND] {
        for (start, _name) in text.match_indices(name) {
            starts.push(start);
        }
    }
    starts.sort_unstable();
    starts.dedup();
    for start in starts {
        // What: the text from this place to the end of the file.
        // Why: the builder and the call's arguments are read from here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rest = text.slice(start);
        // ```
        let rest: &str = &text[start..];
        let Some(builder) = builder_at(rest) else {
            continue;
        };
        // What: the text of this call's line from its start to the call.
        // Why: it says whether the call stands in a comment or is the declaration of the builder itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const before = text.slice(text.lastIndexOf('\n', start) + 1, start);
        // ```
        let line_start: usize = text[..start]
            .rfind('\n')
            .map_or(0, |offset| return offset + 1);
        let before: &str = &text[line_start..start];
        // What: a comment line, a declaration whose parenthesis the declaration's own line opens, or a doc comment's
        //  type line, none of which is a call the crate makes.
        // Why: a declaration may write its parameter list on the line after `fn name(`,
        //  which the older check alone missed and would report as a call whose first argument is a type.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (before.trimStart().startsWith('//') || before.trimEnd().endsWith('fn') || before.trimStart().startsWith('*')) continue;
        // ```
        if before.trim_start().starts_with("//")
            || before.trim_start().starts_with('*')
            || before.trim_end().ends_with("fn")
        {
            continue;
        }
        // What: the place of the parenthesis that opens the call's arguments.
        // Why: everything from here to the matching one is what the call takes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const open = start + builder.length;
        // ```
        let open: usize = start + builder.len();
        // What: how many parentheses are open while the call is read, and where it closes.
        // Why: an argument that is itself a call would otherwise end this call at its own parenthesis.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let depth = 0;
        // let close: number | undefined;
        // ```
        let mut depth: usize = 0;
        let mut close: Option<usize> = None;
        for (offset, character) in text[open..].char_indices() {
            if character == '(' {
                depth += 1;
                continue;
            }
            if character != ')' {
                continue;
            }
            depth -= 1;
            if depth == 0 {
                close = Some(open + offset);
                break;
            }
        }
        // What: where the call closes, which every call of these two builders has.
        // Why: the call's words are the text up to here, and a call with no closing parenthesis is a source file this
        //  scan cannot read rather than a call it may skip.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (close === undefined) throw new Error('the call has no closing parenthesis');
        // const closingParenthesis = close;
        // ```
        let Some(closing_parenthesis) = close else {
            panic!(
                "the call at line {} of this text has no closing parenthesis",
                text[..start].matches('\n').count() + 1
            );
        };
        // What: the line the call starts on, counted from one.
        // Why: a failure over this scan names the line, which is what a person opens the file at.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const line = text.slice(0, start).split('\n').length;
        // ```
        let line: usize = text[..start].matches('\n').count() + 1;
        // What: the call's own words, from the builder's name to its closing parenthesis.
        // Why: this is what a listed call is compared with.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const call = oneLine(text.slice(start, close + 1));
        // ```
        let call: String = one_line(&text[start..closing_parenthesis + 1]);
        found.push(FoundCall {
            file: String::new(),
            line,
            builder: builder.to_string(),
            first_argument: one_line(first_argument(&text[open + 1..closing_parenthesis])),
            call,
        });
    }
    return found;
}

/// What:
/// Every call of the two builders in this crate's own code,
/// with the file relative to the crate's root.
/// Why:
/// One function over a folder is what both the control and its own sample read,
/// so the sample proves the reader this control runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function calls_in_the_source(root: string): FoundCall[]
/// ```
fn calls_in_the_source(root: &Path) -> Vec<FoundCall> {
    let mut found: Vec<FoundCall> = Vec::new();
    let (files, _skipped): (Vec<PathBuf>, usize) = source_files(root);
    for path in files {
        let text: String = fs::read_to_string(&path).expect("read a source file");
        let relative: String = path
            .strip_prefix(root)
            .expect("a file under the root")
            .display()
            .to_string();
        for one in calls_in(&text) {
            found.push(FoundCall {
                file: relative.clone(),
                ..one
            });
        }
    }
    found.sort_by(|left, right| {
        return left.file.cmp(&right.file).then(left.line.cmp(&right.line));
    });
    return found;
}

/// What:
/// The control that a sample source text holding a fixed-scope call,
/// a run's-own-scope call,
/// a checkout's call,
/// a builder's declaration,
/// and a comment naming one call,
/// is reported by line and by builder,
/// with the declaration and the comment left out.
/// Why:
/// A scan that found nothing would pass the control below for ever,
/// so the reader is shown to see a call before its silence is worth anything.
#[test]
fn the_scan_reports_a_fixed_scope_call_and_skips_the_runs_own_scope() {
    let sample: &str = r#"
        //! A doc comment naming `the_command(ScopeKind::Repo, "install", "")` is not a call.
        pub fn the_command(scope: ScopeKind, verb: &str, arguments: &str) -> String {
            return String::new();
        }
        fn a_sentence(scope: &Scope) -> String {
            let machine: String = the_command(ScopeKind::Global, "install", "");
            let own: String = the_command(scope.kind, "install", "");
            return format!("{machine} {own}");
        }
        fn a_checkout_sentence() -> String {
            return the_command_in_a_checkout("install", "");
        }
    "#;
    let found: Vec<(usize, String, String, String)> = calls_in(sample)
        .into_iter()
        .map(|one| return (one.line, one.builder, one.first_argument, one.call))
        .collect();

    assert_eq!(
        found,
        vec![
            (
                7,
                THE_COMMAND.to_string(),
                String::from("ScopeKind::Global"),
                String::from("the_command(ScopeKind::Global, \"install\", \"\")"),
            ),
            (
                8,
                THE_COMMAND.to_string(),
                String::from("scope.kind"),
                String::from("the_command(scope.kind, \"install\", \"\")"),
            ),
            (
                12,
                THE_COMMAND_IN_A_CHECKOUT.to_string(),
                String::from("\"install\""),
                String::from("the_command_in_a_checkout(\"install\", \"\")"),
            ),
        ],
        "the scan reports the three calls the sample makes, and neither the declaration nor the comment"
    );
}

/// What:
/// The control that every call of the two builders is either one that writes the run's own scope
/// or one this file lists with the reason its scope is right,
/// and that every call listed is still there.
/// Why:
/// A sentence added with a fixed scope and no reason is the defect this file exists for,
/// and an entry left behind for a call that moved sends a reader to a file that holds nothing.
#[test]
fn every_call_that_spells_a_fixed_scope_is_a_listed_call() {
    let root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let found: Vec<FoundCall> = calls_in_the_source(&root);

    // What: that the walk saw the calls this crate makes, so a scan over nothing cannot pass.
    // Why: every printed sentence of this crate is built by one of these two calls, and a walker that read none of them
    //  would report a source with no call to get wrong.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(callsInTheSource(root).length).toBeGreaterThanOrEqual(AT_LEAST_THIS_MANY_CALLS);
    // ```
    assert!(
        found.len() >= AT_LEAST_THIS_MANY_CALLS,
        "the scan read {} builder calls, and this crate makes at least {AT_LEAST_THIS_MANY_CALLS}",
        found.len()
    );

    let mut unlisted: Vec<String> = Vec::new();
    let mut own_scope: usize = 0;
    for one in &found {
        let follows_the_run: bool = one.builder == THE_COMMAND
            && THE_RUNS_OWN_SCOPE
                .iter()
                .any(|spelling| return *spelling == one.first_argument);
        if follows_the_run {
            own_scope += 1;
            continue;
        }
        let listed: bool = CALLS
            .iter()
            .any(|site| return site.file == one.file && site.call == one.call);
        if !listed {
            unlisted.push(format!(
                "{}:{}: `{}` writes a scope of its own and is in no list of calls",
                one.file, one.line, one.call
            ));
        }
    }
    assert!(
        unlisted.is_empty(),
        "a call of `{THE_COMMAND}` or `{THE_COMMAND_IN_A_CHECKOUT}` prints a command for the scope it names, so it \
         either writes the run's own scope (`scope`, `scope.kind` or `ctx.scope.kind`) or it is listed with the reason \
         its scope is the one the sentence around it needs:\n{}",
        unlisted.join("\n")
    );
    // What: that the scan saw the calls which follow their run, not only the fixed ones.
    // Why: a rule that simply listed every call would pass while saying nothing about the 35 that need no reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(ownScope).toBeGreaterThan(30);
    // ```
    assert!(
        own_scope > 30,
        "the scan read {own_scope} calls that write the run's own scope, which cannot be this crate's source"
    );

    let mut stale: Vec<String> = Vec::new();
    for site in CALLS {
        let counted: usize = found
            .iter()
            .filter(|one| return one.file == site.file && one.call == site.call)
            .count();
        if counted != site.how_many {
            stale.push(format!(
                "{}: `{}` stands {counted} times in the source and the list says {}",
                site.file, site.call, site.how_many
            ));
        }
        assert!(
            !site.why.trim().is_empty(),
            "{}: `{}` is listed with no reason",
            site.file,
            site.call
        );
    }
    assert!(stale.is_empty(), "{}", stale.join("\n"));
}
