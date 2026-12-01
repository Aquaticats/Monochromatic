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
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // printed_remedy/every_command_the_source_prints_is_a_listed_site.test.ts
//! const found = commandsIn(readSourceTree('src'));   // [{file, line, command}]
//! expect(withoutListed(found)).toEqual([]);          // a new sentence fails by file and line
//! expect(staleEntries(found, LISTED)).toEqual([]);   // a site that lost its command fails too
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
        if path.extension().is_none_or(|extension| return extension != "rs") {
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
        if !after_the_space.starts_with(|first: char| return first.is_ascii_alphabetic() || first == '{') {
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
        let listed: bool = LISTED.iter().any(|site| return site.file == one.file
            && site.command == one.command);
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
