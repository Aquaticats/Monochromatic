//! The list of tests red on a bare machine,
//! the step a caller asked for,
//! and the refusals a try call makes before renting.

/// The list file's text,
/// embedded so the program reads it wherever it runs.
pub const RED_ONLY_ON_A_BARE_MACHINE: &str = include_str!("../red-only-on-a-bare-machine.txt");

/// The longest machine name a rented provider accepts,
/// from the scratch script's twenty characters.
pub const MACHINE_NAME_MAX_CHARACTERS: usize = 20;

/// How many failed lines of a message the short output shows.
pub const MESSAGE_LINES_IN_OUTPUT: usize = 4;

/// How many uncommitted paths a refusal names before saying how many more stand.
pub const UNCLEAN_PATHS_IN_REFUSAL: usize = 8;

/// One test always red on a bare machine and the need that machine lacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RedEntry = { name: string; need: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RedEntry {
    /// The test function name as nextest prints it.
    pub name: String,
    /// The need a bare rented machine lacks for that test.
    pub need: String,
}

/// Parse the red-list text:
/// one `name<TAB>need` line each,
/// `#` comments and blank lines skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entries = red_entries_of(text);
/// ```
pub fn red_entries_of(text: &str) -> Result<Vec<RedEntry>, String> {
    let mut entries: Vec<RedEntry> = Vec::new();
    for (index, raw_line) in text.lines().enumerate() {
        let line: &str = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((name, need)) = line.split_once('\t') else {
            return Err(format!(
                "red list line {} has no tab between the test name and its need: {line}",
                index + 1
            ));
        };
        if name.trim().is_empty() || need.trim().is_empty() {
            return Err(format!(
                "red list line {} holds an empty test name or need",
                index + 1
            ));
        }
        if entries.iter().any(|entry| return entry.name == name) {
            return Err(format!("red list names the test {name} more than once"));
        }
        entries.push(RedEntry {
            name: name.to_owned(),
            need: need.trim().to_owned(),
        });
    }
    return Ok(entries);
}

/// The refusal when the worktree has uncommitted files,
/// naming them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = uncommitted_refusal(uncommitted_names);
/// ```
pub fn uncommitted_refusal(names: &[String]) -> Option<String> {
    if names.is_empty() {
        return None;
    }
    let mut message: String = String::from(
        "unfinished files stand in this worktree, so this call refuses; commit them first:",
    );
    for name in names.iter().take(UNCLEAN_PATHS_IN_REFUSAL) {
        message.push_str("\n  ");
        message.push_str(name.as_str());
    }
    if names.len() > UNCLEAN_PATHS_IN_REFUSAL {
        message
            .push_str(format!("\n  and {} more", names.len() - UNCLEAN_PATHS_IN_REFUSAL).as_str());
    }
    return Some(message);
}

/// Read the uncommitted path names from `git status --porcelain` output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = uncommitted_names_of(statusText);
/// ```
pub fn uncommitted_names_of(status_text: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for line in status_text.lines() {
        if line.len() < 4 || line.starts_with("!!") {
            continue;
        }
        let path: &str = line[3..].trim();
        if path.is_empty() {
            continue;
        }
        names.push(path.to_owned());
    }
    return names;
}

/// The refusal when the machine name is longer than the provider allows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if ([...name].length > 20) throw new Error(...);
/// ```
pub fn name_refusal(name: &str) -> Option<String> {
    let length: usize = name.chars().count();
    if length <= MACHINE_NAME_MAX_CHARACTERS {
        return None;
    }
    return Some(format!(
        "the name '{name}' is longer than {MACHINE_NAME_MAX_CHARACTERS} characters; give a shorter machine name"
    ));
}

/// One test step's words,
/// or the refusal for a word that is none of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const step = try_step_of(words);
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TryStep {
    /// rustfmt and Clippy over all targets of the wrapper crate.
    Compile,
    /// Only nextest tests whose name holds one of the words.
    Tests(
        /// The words,
        /// each a plain part of a test name.
        Vec<String>,
    ),
    /// Clippy of fuzz,
    /// bench and mutation and the fuzz package's tests.
    Siblings,
    /// The tests of cli.container-tests,
    /// optionally filtered by words of their names.
    ContainerTests(
        /// The words,
        /// each a plain part of a test name.
        Vec<String>,
    ),
    /// All tests,
    /// every Clippy and the type checks.
    Whole,
}

/// Read the step word and its test filters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const step = parseTryStep(words);
/// ```
pub fn try_step_of(words: &[String]) -> Result<TryStep, String> {
    let Some(first) = words.first() else {
        return Err(String::from(
            "compile, tests, siblings, container-tests or whole?",
        ));
    };
    match first.as_str() {
        "compile" => return Ok(TryStep::Compile),
        "siblings" => return Ok(TryStep::Siblings),
        "whole" => return Ok(TryStep::Whole),
        "container-tests" => {
            return Ok(TryStep::ContainerTests(words[1..].to_vec()));
        }
        "tests" => {
            let filters: Vec<String> = words[1..].to_vec();
            if filters.is_empty() {
                return Err(String::from(
                    "tests needs at least one word of the test names to run",
                ));
            }
            return Ok(TryStep::Tests(filters));
        }
        _other => {
            return Err(String::from(
                "compile, tests, siblings, container-tests or whole?",
            ));
        }
    }
}

/// Whether a failed test name is in the list.
pub fn entry_of<'a>(
    entries: &'a [RedEntry],
    name: &str,
) -> Option<&'a RedEntry> {
    return entries.iter().find(|entry| {
        return name == entry.name || name.ends_with(format!("::{}", entry.name).as_str());
    });
}

/// Whether one listed test matches the words a tests step gave.
pub fn matches_filter(
    name: &str,
    filters: &[String],
) -> bool {
    return filters
        .iter()
        .any(|word| return name.contains(word.as_str()));
}
