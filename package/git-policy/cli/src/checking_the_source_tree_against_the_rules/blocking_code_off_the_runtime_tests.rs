//! The scan that keeps blocked code off the runtime's workers.
//! What:
//!  A check of the crate's own source text that fails when release code starts a thread,
//!  pauses on a blocking clock,
//!  starts a child outside the retried start,
//!  or does blocking storage work or a blocking wait inside a task the runtime polls.
//! Why:
//!  The owner's move to tokio is "Full on tokio.
//! Multi-thread."
//! (`doc/planning/git-policy-cli-full-tokio.md`),
//! and the owner's rules that
//!  bind it are "nothing should ever wait forever or indefinitely" and "Commits should never fail."
//!  A worker that blocks stops the tasks that would end its wait,
//!  which is how a wait with a timer in it still outlives the timer.
//!  The plan's step T13 names three of these guards (no `std::thread`,
//!  no `std::process::Command` outside the guarded start,
//!  no `thread::sleep`),
//!  and the runtime's own rule adds the fourth (a blocking call reachable from a task).
//!  Each finding is either fixed or named in
//! `blocking_code_off_the_runtime_rules_tests.rs` with the reason it stays and what removes it,
//!  so the list shrinks as the move lands and a new one fails the suite.
//!
//! The scan is textual,
//! and it says where it is coarse:
//! it reads one file at a time,
//!  it follows no call at all,
//!  not even one to a helper of the same file,
//!  and a fork of one line across two lines is read only where the next line is joined to it.
//!  Everything else the crate can see in one file is covered:
//!  the file's code lines,
//!  the bodies of functions that build a `Command`,
//!  and the bodies of `async fn`s outside the closures that hand their work to the blocking pool.
//!  Comments and the characters inside string,
//!  character and raw string literals are replaced by spaces before any rule reads a line,
//!  so a `"{{"` in a format text neither opens a block nor hides one,
//!  a storage call a literal or a comment names is never a finding,
//!  and a file whose braces still do not balance is an error rather than a file the scan skips.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // source_guard/blocking_code_off_the_runtime_tests.ts: one check over the crate's own text.
//! ```

use std::path::Path;

/// The forbidden work and the justified exceptions.
#[path = "blocking_code_off_the_runtime_rules_tests.rs"]
mod rules;
use rules::{
    ALLOWED,
    Allowed,
    Place,
    RULES,
    Rule,
};

use crate::checking_the_source_tree_against_the_rules::source_scan_tests::tree::{
    CrateRoot,
    classified_sources,
};
use crate::checking_the_source_tree_against_the_rules::source_scan_tests::{
    real_roots,
    source_root,
};

/// Controls of this scan on fixture trees.
#[path = "blocking_code_off_the_runtime_fixture_tests.rs"]
mod fixtures;

/// One rule match:
/// the source file as a path relative to `src`,
/// the rule that matched,
/// and the line number.
type Finding = (String, &'static str, usize);

/// The lines of one function,
/// with the next line joined so a call split over two lines still reads.
type BodyLines = Vec<(usize, String, String)>;

/// What:
///  `struct Function { ... }` is one function of a source file:
/// its name,
/// whether it is `async`,
/// whether its body builds or names a `Command`,
/// and the lines of its body that run on the task the runtime polls.
/// Why:
///  The three rules that are not about a whole file need to know which function a line is in,
/// and an `async fn` is the smallest unit the compiler lets one task poll.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Function = { name: string; isAsync: boolean; holdsACommand: boolean; taskLines: BodyLines }
/// ```
#[derive(Debug)]
struct Function {
    /// The name the signature gives.
    name: String,
    /// Whether the signature says `async`.
    is_async: bool,
    /// Whether the body builds or names `std::process::Command`,
    /// which is where a start belongs to a command.
    holds_a_command: bool,
    /// The body's lines that are not inside a closure handed to the blocking pool.
    task_lines: BodyLines,
}

/// The release source files under `root`,
/// as `/`-separated paths relative to it:
/// every file the module tree reaches from a crate root through declarations that no `cfg(test)` gates.
fn release_sources_in(
    root: &Path,
    roots: &[CrateRoot],
) -> Result<Vec<String>, String> {
    let mut found: Vec<String> = Vec::new();
    for file in classified_sources(root, roots)? {
        if !file.test_only {
            found.push(file.path);
        }
    }
    return Ok(found);
}

/// The lines of a source file that are code,
/// with the following line joined so a call split over two lines still reads.
fn code_lines(read: &ReadCode) -> BodyLines {
    let mut code: BodyLines = Vec::new();
    for (index, line) in read.masked.iter().enumerate() {
        let trimmed: &str = line.trim_start();
        // A line that is only a comment or the inside of a literal runs nothing.
        if trimmed.is_empty() {
            continue;
        }
        let next: &str = read.masked.get(index + 1).map_or("", |following| {
            return following.trim_start();
        });
        code.push((index + 1, trimmed.to_owned(), format!("{trimmed} {next}")));
    }
    return code;
}

/// Where the reader of one source file is.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Scanner {
    /// Ordinary code.
    Code,
    /// A `//` comment,
    /// to the end of the line.
    LineComment,
    /// A `/* */` comment,
    /// with how many are open.
    BlockComment(usize),
    /// A `"..."` string.
    Text,
    /// A `'c'` character literal.
    Character,
    /// An `r"..."`,
    /// `r#"..."#` or `br#"..."#` raw string,
    /// with how many `#` it opened with.
    Raw(usize),
}

/// What:
///  One source file read as code:
///  its lines with every comment and every character inside a literal replaced by spaces,
///  and the braces each line opens and closes.
/// Why:
///  A rule that asks whether a line runs a call must read the code of that line:
///  a storage call a string literal or a comment names is text,
///  and reporting it rejects release source that runs nothing.
///  A replaced character keeps its place,
///  so every line number and every column stays where the file put it and a finding still names the line a person
///  reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReadCode = {
///   masked: string[]
///   braces: [number, number][]
/// }
/// ```
pub(super) struct ReadCode {
    /// One entry per line of the file:
    /// the line's code,
    /// with a space wherever a comment or a literal put a character.
    /// The slot glue's order check in `slot_command_reads_its_words_first_tests.rs` reads a function body through it,
    /// so both scans blank a comment or a literal the same way.
    pub(super) masked: Vec<String>,
    /// For each line:
    /// the `{` and `}` that are code rather than comment or literal text.
    braces: Vec<(usize, usize)>,
}

/// What:
///  `blank` puts one space in the masked text for each character a comment or a literal held.
/// Why:
///  A replaced character keeps its place,
///  so the line break it sat beside stays where the file put it and a finding still names the line a person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blank(masked: string[], count: number): void
/// ```
fn blank(
    masked: &mut Vec<char>,
    count: usize,
) {
    for _ in 0..count {
        masked.push(' ');
    }
}

/// What:
///  `fn read_the_code_of(text: &str) -> Result<ReadCode, String>` reads one source file once:
///  its code without comments or literal characters,
///  and the braces that code holds.
/// Why:
///  A function's body is found by its braces,
/// and the crate writes `format!("{{\"schemaVersion\":{SCHEMA_VERSION}")`,
/// `b"@{"` and `'\u{8}'`,
///  whose braces close nothing;
///  counting them would end a body early or lose the end of the file.
///  The same reading decides what a rule may match,
///  so the two can never disagree about where a literal ends.
///  An unterminated literal or block comment means the file cannot be read,
/// which is an error and not a file the scan skips.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheCodeOf(text: string): ReadCode  // throws Error
/// ```
///  The slot glue's order check reads a function body through the same reading,
/// so prose about a read is never taken for a read in either scan.
pub(super) fn read_the_code_of(text: &str) -> Result<ReadCode, String> {
    let characters: Vec<char> = text.chars().collect();
    let mut masked: Vec<char> = Vec::with_capacity(characters.len());
    let mut counts: Vec<(usize, usize)> = vec![(0, 0)];
    let mut scanner: Scanner = Scanner::Code;
    let mut index: usize = 0;
    while index < characters.len() {
        let character: char = characters[index];
        let next: Option<char> = characters.get(index + 1).copied();
        if character == '\n' {
            masked.push('\n');
            counts.push((0, 0));
            if scanner == Scanner::LineComment {
                scanner = Scanner::Code;
            }
            index += 1;
            continue;
        }
        match scanner {
            Scanner::Code => match character {
                '/' if next == Some('/') => {
                    scanner = Scanner::LineComment;
                    blank(&mut masked, 2);
                    index += 2;
                }
                '/' if next == Some('*') => {
                    scanner = Scanner::BlockComment(1);
                    blank(&mut masked, 2);
                    index += 2;
                }
                '"' => {
                    scanner = Scanner::Text;
                    blank(&mut masked, 1);
                    index += 1;
                }
                'r' | 'b' => {
                    let mut hashes: usize = 0;
                    let mut cursor: usize = index + 1;
                    while characters.get(cursor) == Some(&'#') {
                        hashes += 1;
                        cursor += 1;
                    }
                    match characters.get(cursor) {
                        Some('"') => {
                            scanner = if character == 'r' {
                                Scanner::Raw(hashes)
                            } else {
                                Scanner::Text
                            };
                            blank(&mut masked, cursor + 1 - index);
                            index = cursor + 1;
                        }
                        Some('\'') if character == 'b' => {
                            scanner = Scanner::Character;
                            blank(&mut masked, cursor + 1 - index);
                            index = cursor + 1;
                        }
                        _ => {
                            masked.push(character);
                            index += 1;
                        }
                    }
                }
                '\'' => {
                    // A character literal is one character or one escape and then its own quote; a lifetime is
                    // neither, and the escape `\u{8}` carries braces of its own.
                    let mut cursor: usize = index + 1;
                    let mut closed: bool = false;
                    if characters.get(cursor) != Some(&'\\')
                        && characters.get(cursor + 1) == Some(&'\'')
                    {
                        cursor += 2;
                        closed = true;
                    } else if characters.get(cursor) == Some(&'\\') {
                        cursor += 1;
                        let mut inner_braces: usize = 0;
                        while let Some(inner) = characters.get(cursor).copied() {
                            if inner == '\n' {
                                break;
                            }
                            if inner == '{' {
                                inner_braces += 1;
                            }
                            if inner == '}' {
                                inner_braces = inner_braces.saturating_sub(1);
                            }
                            if inner == '\'' && inner_braces == 0 {
                                cursor += 1;
                                closed = true;
                                break;
                            }
                            cursor += 1;
                        }
                    }
                    let consumed: usize = if closed { cursor - index } else { 1 };
                    blank(&mut masked, consumed);
                    index += consumed;
                }
                '{' => {
                    if let Some(line) = counts.last_mut() {
                        line.0 += 1;
                    }
                    masked.push(character);
                    index += 1;
                }
                '}' => {
                    if let Some(line) = counts.last_mut() {
                        line.1 += 1;
                    }
                    masked.push(character);
                    index += 1;
                }
                _ => {
                    masked.push(character);
                    index += 1;
                }
            },
            Scanner::Text => match character {
                // A line continuation keeps the string open across the line break, and the break still starts a line.
                '\\' if next == Some('\n') => {
                    blank(&mut masked, 1);
                    index += 1;
                }
                '\\' => {
                    blank(&mut masked, 2);
                    index += 2;
                }
                '"' => {
                    scanner = Scanner::Code;
                    blank(&mut masked, 1);
                    index += 1;
                }
                _ => {
                    blank(&mut masked, 1);
                    index += 1;
                }
            },
            Scanner::Character => match character {
                '\\' => {
                    blank(&mut masked, 2);
                    index += 2;
                }
                '\'' => {
                    scanner = Scanner::Code;
                    blank(&mut masked, 1);
                    index += 1;
                }
                _ => {
                    blank(&mut masked, 1);
                    index += 1;
                }
            },
            Scanner::Raw(hashes) => {
                // A raw string ends at the first `"` its own count of `#` follows; any other `"` is its text.
                let mut cursor: usize = index + 1;
                let mut seen: usize = 0;
                while seen < hashes && characters.get(cursor) == Some(&'#') {
                    seen += 1;
                    cursor += 1;
                }
                if character == '"' && seen == hashes {
                    scanner = Scanner::Code;
                    blank(&mut masked, cursor - index);
                    index = cursor;
                } else {
                    blank(&mut masked, 1);
                    index += 1;
                }
            }
            Scanner::LineComment => {
                blank(&mut masked, 1);
                index += 1;
            }
            Scanner::BlockComment(depth) => {
                if character == '*' && next == Some('/') {
                    scanner = if depth <= 1 {
                        Scanner::Code
                    } else {
                        Scanner::BlockComment(depth - 1)
                    };
                    blank(&mut masked, 2);
                    index += 2;
                } else if character == '/' && next == Some('*') {
                    scanner = Scanner::BlockComment(depth + 1);
                    blank(&mut masked, 2);
                    index += 2;
                } else {
                    blank(&mut masked, 1);
                    index += 1;
                }
            }
        }
    }
    if scanner != Scanner::Code && scanner != Scanner::LineComment {
        return Err(String::from(
            "a literal or a block comment is not closed, so this file cannot be read",
        ));
    }
    let read_text: String = masked.into_iter().collect();
    let masked_lines: Vec<String> = read_text.split('\n').map(String::from).collect();
    return Ok(ReadCode {
        masked: masked_lines,
        braces: counts,
    });
}

/// The braces of each line of `text` that are code rather than comment or literal text.
fn braces_outside_literals(text: &str) -> Result<Vec<(usize, usize)>, String> {
    return Ok(read_the_code_of(text)?.braces);
}

/// The `async` flag of a line that starts a function signature,
/// and the function's name;
/// `None` on every other line.
fn signature_of(line: &str) -> Option<(String, bool)> {
    let trimmed: &str = line.trim_start();
    let at: usize = trimmed.find("fn ")?;
    let prefix: &str = &trimmed[..at];
    let words: Vec<&str> = prefix.split_whitespace().collect();
    let allowed: [&str; 4] = ["pub", "async", "unsafe", "const"];
    if !words.iter().all(|word| {
        return allowed.contains(word) || word.starts_with("pub(");
    }) {
        return None;
    }
    let rest: &str = &trimmed[at + "fn ".len()..];
    let name: String = rest
        .chars()
        .take_while(|letter| {
            return letter.is_alphanumeric() || *letter == '_';
        })
        .collect();
    if name.is_empty() {
        return None;
    }
    return Some((name, words.contains(&"async")));
}

/// The closures of a file that hand their body to the blocking pool,
/// whose work is off the runtime by design.
const POOL_CALLS: &[&str] = &[
    "spawn_blocking(",
    "run_blocking_job(",
    "run_blocking_job_within_the_budget(",
    "run_awaiting_blocking_job(",
];

/// Whether a line hands a closure to the blocking pool,
/// so the closure's body is off the runtime.
fn opens_a_pool_body(line: &str) -> bool {
    return POOL_CALLS.iter().any(|call_name| {
        return line.contains(call_name) && line.contains('{');
    });
}

/// What:
///  `fn functions_in(text: &str) -> Result<Vec<Function>, String>` splits one source file into its functions.
/// Why:
///  A rule that asks what runs on a task,
/// or where a `Command` is built,
/// needs the body of each function and nothing of its neighbours;
///  a file whose braces do not balance is an error rather than a file the scan silently skips.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function functionsIn(text: string): Function[]  // throws Error
/// ```
fn functions_in(text: &str) -> Result<Vec<Function>, String> {
    let read: ReadCode = read_the_code_of(text)?;
    let code: BodyLines = code_lines(&read);
    let counts: Vec<(usize, usize)> = read.braces;
    let mut found: Vec<Function> = Vec::new();
    let mut depth: usize = 0;
    let mut building: Option<(String, bool, usize, bool, usize)> = None;
    for (index, (opened, closed)) in counts.iter().enumerate() {
        let number: usize = index + 1;
        // A signature is code, so a line that only a comment or a literal holds is never one.
        let line: &str = read.masked.get(index).map_or("", |masked| {
            return masked.as_str();
        });
        let signature: Option<(String, bool)> = if building.is_none() {
            signature_of(line)
        } else {
            None
        };
        if let Some((name, is_async)) = signature {
            building = Some((name, is_async, depth, false, number));
        }
        depth += opened;
        depth = depth.saturating_sub(*closed);
        let Some((_name, _is_async, starts_at, opened_body, _first_line)) = building.as_mut()
        else {
            continue;
        };
        if depth > *starts_at || *opened > 0 {
            *opened_body = true;
        }
        let ended: bool = (*opened_body && depth == *starts_at)
            || (line.trim_end().ends_with(';') && depth == *starts_at);
        if !ended {
            continue;
        }
        let (name, is_async, _, _, first_line) = building.take().expect("the function being built");
        let inside: BodyLines = code
            .iter()
            .filter(|(line_number, _, _)| {
                return *line_number >= first_line && *line_number <= number;
            })
            .cloned()
            .collect();
        found.push(function_of(name, is_async, inside)?);
    }
    if building.is_some() || depth != 0 {
        return Err(String::from(
            "the braces of this file do not balance, so its functions cannot be read",
        ));
    }
    return Ok(found);
}

/// What:
///  `fn function_of(name: String, is_async: bool, inside: BodyLines) -> Function` is one function,
///  with the lines of its body that run on the task the runtime polls.
/// Why:
///  A closure handed to the blocking pool is off the runtime,
/// so its lines are not the task's;
///  every other line of an `async fn` is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function functionOf(name: string, isAsync: boolean, inside: BodyLines): Function
/// ```
fn function_of(
    name: String,
    is_async: bool,
    inside: BodyLines,
) -> Result<Function, String> {
    let joined_text: String = inside
        .iter()
        .map(|(_, line, _)| {
            return line.as_str();
        })
        .collect::<Vec<&str>>()
        .join("\n");
    let counts: Vec<(usize, usize)> = braces_outside_literals(joined_text.as_str())?;
    let mut depth: usize = 0;
    let mut pool_from: Option<usize> = None;
    let mut task_lines: BodyLines = Vec::new();
    for (index, (number, line, joined)) in inside.iter().enumerate() {
        let (opened, closed) = counts.get(index).copied().unwrap_or((0, 0));
        let trimmed: &str = line.trim_start();
        depth += opened;
        depth = depth.saturating_sub(closed);
        let already: bool = pool_from.is_some();
        if !already && opens_a_pool_body(trimmed) {
            pool_from = Some(depth);
            continue;
        }
        if already {
            // The pool's closure closed on this line, so the task's own work starts again here.
            let left_the_pool: bool = pool_from.is_some_and(|pool_depth| {
                return depth < pool_depth;
            });
            if left_the_pool {
                pool_from = None;
                task_lines.push((*number, line.clone(), joined.clone()));
            }
            continue;
        }
        task_lines.push((*number, line.clone(), joined.clone()));
    }
    let holds_a_command: bool = inside.iter().any(|(_, _, joined)| {
        return joined.contains("Command");
    });
    return Ok(Function {
        name,
        is_async,
        holds_a_command,
        task_lines,
    });
}

/// Every `(relative path, rule id, line number)` the rules find in the release sources of `root`.
fn findings_in(
    root: &Path,
    roots: &[CrateRoot],
) -> Result<Vec<Finding>, String> {
    let mut found: Vec<Finding> = Vec::new();
    for name in release_sources_in(root, roots)? {
        let text: String = std::fs::read_to_string(root.join(name.as_str()))
            .map_err(|error| return format!("cannot read {name}: {error}"))?;
        let read: ReadCode =
            read_the_code_of(text.as_str()).map_err(|error| return format!("{name}: {error}"))?;
        let functions: Vec<Function> =
            functions_in(text.as_str()).map_err(|error| return format!("{name}: {error}"))?;
        let mut places: Vec<(Place, BodyLines)> = Vec::new();
        places.push((Place::Everywhere, code_lines(&read)));
        let command_lines: BodyLines = functions
            .iter()
            .filter(|function| {
                return function.holds_a_command;
            })
            .flat_map(|function| {
                return function.task_lines.iter().cloned();
            })
            .collect();
        places.push((Place::InACommandFunction, command_lines));
        let task_lines: BodyLines = functions
            .iter()
            .filter(|function| {
                return function.is_async;
            })
            .flat_map(|function| {
                return function.task_lines.iter().cloned();
            })
            .collect();
        places.push((Place::OnATask, task_lines));
        for (place, lines) in places {
            for (number, line, joined) in lines {
                for rule in RULES {
                    if rule.place != place {
                        continue;
                    }
                    if (rule.matches)(line.as_str(), joined.as_str()) {
                        found.push((name.clone(), rule.id, number));
                    }
                }
            }
        }
    }
    return Ok(found);
}

/// The findings in this crate's own release sources.
fn findings() -> Vec<Finding> {
    return findings_in(&source_root(), &real_roots()).expect("the crate's release sources");
}

/// The findings no `allowed` entry excuses,
/// each as a `file:line [rule] reason` text.
fn unexplained(
    found: &[Finding],
    allowed: &[Allowed],
) -> Vec<String> {
    return found
        .iter()
        .filter(|(file, rule, _)| {
            return !allowed.iter().any(|entry| {
                return entry.file == file && entry.rule == *rule;
            });
        })
        .map(|(file, rule, number)| {
            let reason: &str = RULES
                .iter()
                .find(|candidate| {
                    return candidate.id == *rule;
                })
                .map_or("", |matched| {
                    return matched.reason;
                });
            return format!("{file}:{number} [{rule}] {reason}");
        })
        .collect();
}

/// The `allowed` entries no finding matches,
/// each as a `file [rule]: why` text.
fn stale(
    found: &[Finding],
    allowed: &[Allowed],
) -> Vec<String> {
    return allowed
        .iter()
        .filter(|entry| {
            return !found.iter().any(|(file, rule, _)| {
                return entry.file == file && entry.rule == *rule;
            });
        })
        .map(|entry| format!("{} [{}]: {}", entry.file, entry.rule, entry.why))
        .collect();
}

/// No release code starts a thread,
/// pauses on a blocking clock,
/// starts a child outside the retried start,
/// or does blocking work inside a task,
/// beyond the listed exceptions.
#[test]
fn the_release_code_keeps_blocking_work_off_the_runtime() {
    let unexplained: Vec<String> = unexplained(findings().as_slice(), ALLOWED);
    assert!(
        unexplained.is_empty(),
        "the runtime's workers only await: a thread, a sleeping clock, a child start outside `start_retry` or a blocking \
         call inside a task stops the tasks that would end its wait (doc/planning/git-policy-cli-full-tokio.md, step T13); \
         fix it or name it in ALLOWED with what removes it:\n{}",
        unexplained.join("\n")
    );
}

/// Every listed exception still matches code,
/// so the list shrinks as the move lands.
#[test]
fn every_listed_exception_still_matches_code() {
    let stale: Vec<String> = stale(findings().as_slice(), ALLOWED);
    assert!(
        stale.is_empty(),
        "remove these entries from ALLOWED, their code is gone:\n{}",
        stale.join("\n")
    );
}

/// The rules fire on the text they exist for,
/// so a rule that stopped matching would fail here.
#[test]
fn each_rule_fires_on_its_own_forbidden_text() {
    let samples: &[(&str, &str)] = &[
        (
            "thread-start",
            "let started = std::thread::Builder::new().spawn(move || work());",
        ),
        ("blocking-sleep", "std::thread::sleep(POLL_PAUSE);"),
        ("unretried-start", "let output = command.output();"),
        (
            "unretried-built-start",
            "let output = git_command(real_git, arguments, overlay).output();",
        ),
        (
            "storage-read-on-a-task",
            "let head = std::fs::read_to_string(git_dir.join(\"HEAD\"));",
        ),
        (
            "blocking-wait-on-a-task",
            "let answered = replies.recv_timeout(ceiling);",
        ),
        (
            "blocking-library-start-on-a-task",
            "let ended = start_and_wait_until_it_answers(&background, wait, server);",
        ),
        (
            "plain-tokio-fs",
            "let metadata = tokio::fs::metadata(path).await;",
        ),
        (
            "block-in-place",
            "let value = tokio::task::block_in_place(|| read_it());",
        ),
    ];
    for &(id, sample) in samples {
        let rule: &Rule = RULES
            .iter()
            .find(|candidate| {
                return candidate.id == id;
            })
            .expect("rule exists");
        assert!(
            (rule.matches)(sample, sample),
            "{id} did not match {sample}"
        );
    }
    assert_eq!(RULES.len(), samples.len());
}

/// The scan reads the release sources of this crate,
/// and it sees the functions of a real file with their `async` flag.
#[test]
fn the_scan_reads_the_release_sources_and_their_functions() {
    let root = source_root();
    let sources: Vec<String> =
        release_sources_in(&root, &real_roots()).expect("the crate's release sources");
    assert!(sources.iter().any(|path| {
        return Path::new(path).ends_with("name_held_while_one_thread_publishes_it.rs");
    }));
    // What: The classification the scan is built on, read once more here.
    // Why:  A file name says nothing about what compiles it: the scan's own tree does, and a gate that was lost
    //       shows as a file the tree calls test-only standing among the release sources.
    let classified =
        classified_sources(&root, &real_roots()).expect("the crate's classified sources");
    let compiled_for_tests: Vec<&String> = classified
        .iter()
        .filter(|file| return file.test_only && sources.contains(&file.path))
        .map(|file| return &file.path)
        .collect();
    assert!(
        compiled_for_tests.is_empty(),
        "a scan of the release sources handed back files the build compiles only for tests, which means a \
         declaration reaching one of them has lost its gate: {compiled_for_tests:?}"
    );
    assert!(
        classified.iter().any(|file| return file.test_only),
        "the tree classifies every source as release, so this control would pass a list that stopped reading gates"
    );
    let text: String =
        std::fs::read_to_string(root.join("../../../parallel-work-within-a-budget/core-rust/src/running_independent_jobs_side_by_side/blocking_job.rs")).expect("a release file");
    let functions: Vec<Function> =
        functions_in(text.as_str()).expect("the functions of a release file");
    let awaiting: Vec<&Function> = functions
        .iter()
        .filter(|function| {
            return function.is_async;
        })
        .collect();
    assert_eq!(
        awaiting.len(),
        1,
        "{:?}",
        awaiting
            .iter()
            .map(|function| return function.name.as_str())
            .collect::<Vec<&str>>()
    );
    assert_eq!(awaiting[0].name, "run_blocking_job");
}

/// The files whose text holds a brace inside a string or a character literal still split into functions,
/// so the reader of literals cannot end a body early and the scan cannot fall out of step.
#[test]
fn a_file_with_braces_in_its_literals_still_splits_into_functions() {
    let root = source_root();
    let files: [&str; 4] = [
        "saving_copies_of_what_a_command_would_throw_away/keeping_the_copies_and_audit_of_discarded_work/branch_delete_audit.rs",
        "waits_logs_names_and_checksums_used_everywhere/why_the_engine_failed_and_where_a_policy_runs/messages_as_json_lines.rs",
        "running_every_check_in_order/the_repository_facts_the_transforms_and_the_events_of_a_check/events_of_a_policy_pass.rs",
        "reading_what_git_saved_on_disk/reading_branches_tags_and_markers/refs_in_files.rs",
    ];
    for file in files {
        let text: String = std::fs::read_to_string(root.join(file)).expect("a release file");
        let functions: Vec<Function> = functions_in(text.as_str()).unwrap_or_else(|error| {
            panic!("{file}: {error}");
        });
        assert!(!functions.is_empty(), "{file} holds functions");
    }
}

/// A file whose braces do not balance is an error,
/// never a file that is silently skipped.
#[test]
fn a_file_with_unbalanced_braces_is_an_error() {
    let outcome = functions_in("fn half_a_function() {\n    let value = 1;\n");
    assert!(outcome.is_err(), "{outcome:?}");
}

/// A file with a literal that never closes is an error,
/// so an unterminated string hides no code from the scan.
#[test]
fn a_file_with_an_unterminated_literal_is_an_error() {
    let outcome = braces_outside_literals("fn a() {\n    let text = \"starts and never ends;\n");
    assert!(outcome.is_err(), "{outcome:?}");
}

/// The scan of the real crate reads every release file,
/// so a file it cannot read is an error and not a pass.
#[test]
fn the_scan_of_the_real_crate_answers_findings_and_never_an_empty_pass() {
    let found: Vec<Finding> = findings();
    assert!(
        !found.is_empty(),
        "the crate still holds blocking work the move has not converted"
    );
    assert!(found.iter().all(|(file, rule, number)| {
        return !file.is_empty() && !rule.is_empty() && *number > 0;
    }));
}
