//! Action words,
//! fail modes and shell word lines for rented machine actions.

/// Import the folder name where a rented machine keeps its sidecar files.
use crate::remote_machine_layout::RENTED_SIDECAR_DIR;
/// Import the shell quoting helper that turns each action's words into one safe shell line.
use git_policy_rented_try::guest_script_script_text::shell_quote;

/// The actions a round runs on a rented machine.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RentedAction {
    /// The wrapper's check action,
    /// the first gate step.
    Check,
    /// The Clippy lint action,
    /// run under the locked toolchain.
    Clippy,
    /// The test action running the nextest suites.
    Test,
    /// The test action limited to one already built test binary.
    TestBinary,
}

/// Reads and prints an action's command-line word,
/// parses a word back and lists its shell words.
impl RentedAction {
    /// The action's word on the command line and in log names.
    pub fn as_str(self) -> &'static str {
        return match self {
            RentedAction::Check => "check",
            RentedAction::Clippy => "clippy",
            RentedAction::Test => "test",
            RentedAction::TestBinary => "test-binary",
        };
    }

    /// Read one action word,
    /// or nothing for another word.
    pub fn parse(word: &str) -> Option<RentedAction> {
        return match word {
            "check" => Some(RentedAction::Check),
            "clippy" => Some(RentedAction::Clippy),
            "test" => Some(RentedAction::Test),
            "test-binary" => Some(RentedAction::TestBinary),
            _ => None,
        };
    }

    /// Whether this action runs nextest and takes fail mode and filters.
    pub fn is_test_action(self) -> bool {
        return matches!(self, RentedAction::Test | RentedAction::TestBinary);
    }

    /// The action's own cargo words before caller filters.
    pub fn words(self) -> &'static [&'static str] {
        return match self {
            RentedAction::Check => &["cargo", "check", "--locked", "--offline", "--all-targets"],
            RentedAction::Clippy => &[
                "cargo",
                "clippy",
                "--locked",
                "--offline",
                "--all-targets",
                "--",
                "-D",
                "warnings",
            ],
            RentedAction::Test => &[
                "cargo",
                "nextest",
                "run",
                "--locked",
                "--offline",
                "--lib",
                "--features",
                "test-only-switches",
                NO_FAIL_FAST_WORD,
            ],
            RentedAction::TestBinary => &[
                "cargo",
                "nextest",
                "run",
                "--locked",
                "--offline",
                "--test",
                "native_binary",
                "--features",
                "test-only-switches",
                NO_FAIL_FAST_WORD,
            ],
        };
    }
}

/// The word a test run carries unless its caller asks it to stop.
pub const NO_FAIL_FAST_WORD: &str = "--no-fail-fast";

/// The word a caller gives so a test run stops at its first failure.
pub const FAIL_FAST_WORD: &str = "--fail-fast";

/// Whether one word is a fail mode word.
pub fn is_fail_mode_word(word: &str) -> bool {
    return word == NO_FAIL_FAST_WORD || word == FAIL_FAST_WORD;
}

/// The prefix of the line naming sources whose content changed since the last unpack.
pub const CHANGED_SOURCES_LINE_START: &str =
    "RENTED-MACHINE: sources changed since the last unpack";

/// The sidecar compile words,
/// matching the sidecar's lint.types target.
pub const SIDECAR_CHECK_WORDS: [&str; 5] =
    ["cargo", "check", "--all-targets", "--locked", "--offline"];

/// The memory sample interval in seconds.
pub const MEMORY_SAMPLE_SECONDS: &str = "1";

/// The awk program that prints memory in use in MiB from procfs.
pub const MEMORY_SAMPLE_AWK: &str = "awk '/^MemTotal:/{total=$2} /^MemAvailable:/{available=$2} END{print int((total-available)/1024)}' /proc/meminfo";

/// The words one action hands cargo,
/// including caller filters.
pub fn cargo_words_of(
    action: RentedAction,
    filter_words: &[String],
) -> Vec<String> {
    let own: &[&str] = action.words();
    if !action.is_test_action() {
        let mut words: Vec<String> = own.iter().map(|word| return (*word).to_string()).collect();
        words.extend(filter_words.iter().cloned());
        return words;
    }
    let asked_fast: bool = filter_words
        .iter()
        .any(|word| return word == FAIL_FAST_WORD);
    let fail_mode: &str = if asked_fast {
        FAIL_FAST_WORD
    } else {
        NO_FAIL_FAST_WORD
    };
    let mut swapped: Vec<String> = Vec::new();
    let mut own_had_fail_mode: bool = false;
    for word in own {
        if is_fail_mode_word(word) {
            own_had_fail_mode = true;
            swapped.push(fail_mode.to_string());
        } else {
            swapped.push((*word).to_string());
        }
    }
    if !own_had_fail_mode {
        swapped.push(fail_mode.to_string());
    }
    for word in filter_words {
        if !is_fail_mode_word(word) {
            swapped.push(word.clone());
        }
    }
    return swapped;
}

/// Quote every word for the machine's shell and join them with spaces.
pub fn action_words_line_of(words: &[String]) -> String {
    let quoted: Vec<String> = words.iter().map(|word| return shell_quote(word)).collect();
    return quoted.join(" ");
}

/// The lines the check action runs after its own cargo line.
pub fn sidecar_check_lines_of() -> Vec<String> {
    let words: Vec<String> = SIDECAR_CHECK_WORDS
        .iter()
        .map(|word| return (*word).to_string())
        .collect();
    return vec![
        format!("cd {}", shell_quote(RENTED_SIDECAR_DIR)),
        String::from("cargo fetch --locked"),
        action_words_line_of(&words),
    ];
}
