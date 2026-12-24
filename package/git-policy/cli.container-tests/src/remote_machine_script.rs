//! The guest script one rented-machine action runs,
//! its tree manifests and memory sampler.

/// Import the shell quoting helper that wraps each guest path word in single quotes.
use crate::guest_script_script_text::shell_quote;
/// Import the action words,
/// the changed-sources awk text,
/// the memory sampler line and the sidecar check lines that the script text is built from.
use crate::remote_machine_action_words::{
    CHANGED_SOURCES_LINE_START,
    MEMORY_SAMPLE_AWK,
    MEMORY_SAMPLE_SECONDS,
    RentedAction,
    action_words_line_of,
    sidecar_check_lines_of,
};
/// Import the folder and path constants of a rented machine's layout that the script refers to.
use crate::remote_machine_layout::{
    RENTED_ACCOUNT_HOME,
    RENTED_BTRFS_ROOT,
    RENTED_CRATE_DIR,
    RENTED_GIT_PREFIX,
    RENTED_MACHINE_ROOT,
    RENTED_MEMORY_SAMPLES_FILE,
    RENTED_OPENSSH_PREFIX,
    RENTED_REPOSITORY_DIR,
    RENTED_SIDECAR_DIR,
    RENTED_TARGET_DIR,
    repository_dir_of,
};
/// Import the commit checkout options and its script lines that the tree steps include when a fetched commit is given.
use crate::rented_commit_checkout::{
    CommitCheckoutOptions,
    commit_checkout_lines_of,
};

/// The sentence printed when last unpack's checksums match this unpack's,
/// so no file was given the new time.
const NOTHING_CHANGED_SAID: &str = "RENTED-MACHINE: sources changed since the last unpack: none (every file keeps the time the last call gave it)";
/// The sentence printed when the machine holds no earlier manifest,
/// so every file counts as changed.
const NO_EARLIER_TREE_SAID: &str = "RENTED-MACHINE: sources changed since the last unpack: every file, because this machine holds no tree from an earlier call";
/// The separator printed after the changed-sources heading and before the list of paths.
const CHANGED_SOURCES_SAID_BEFORE_THE_LIST: &str = ": ";
/// The closing words printed after the changed-sources list,
/// which say the listed files got this unpack's time.
const CHANGED_SOURCES_SAID_AFTER_THE_LIST: &str = " (given the time of this unpack)";
/// The awk program that compares last unpack's checksum map with this unpack's manifest and prints each file whose checksum changed.
const CHANGED_SOURCES_AWK: &str = "NR == FNR { checksumOfTheLastUnpack[substr($0, 67)] = substr($0, 1, 64); next } { path = substr($0, 67); if (checksumOfTheLastUnpack[path] != substr($0, 1, 64)) print path }";

/// The three manifest files one action keeps its tree comparison in.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TreeManifestFiles {
    /// The manifest file the previous call wrote and this call compares against.
    pub last_unpack: String,
    /// The manifest file this call writes for the next call to compare against.
    pub this_unpack: String,
    /// The file listing the paths this call gave its unpack time.
    pub changed_sources: String,
}

/// The comparison files for one machine root and action.
pub fn tree_manifest_files_of(
    machine_root: &str,
    action: RentedAction,
) -> TreeManifestFiles {
    let action_word: &str = action.as_str();
    return TreeManifestFiles {
        last_unpack: format!("{machine_root}/tree-manifest-of-the-last-unpack-{action_word}.txt"),
        this_unpack: format!("{machine_root}/tree-manifest-of-this-unpack-{action_word}.txt"),
        changed_sources: format!("{machine_root}/changed-sources-{action_word}-gave-a-time.txt"),
    };
}

/// The lines one call runs to replace the tree,
/// compare content and give changed files this unpack's time.
pub fn tree_steps_lines_of(
    machine_root: &str,
    archive_path: &str,
    action: RentedAction,
    fetched_commit: Option<&crate::rented_commit_source::RentedFetchedCommit>,
) -> Vec<String> {
    let repository_dir: String = repository_dir_of(machine_root);
    let manifests: TreeManifestFiles = tree_manifest_files_of(machine_root, action);
    let mut lines: Vec<String> = Vec::new();
    match fetched_commit {
        None => {
            lines.push(format!("rm --recursive --force {repository_dir}"));
            lines.push(format!("mkdir --parents {repository_dir}"));
            lines.push(format!(
                "tar --extract --gzip --file {} --directory {repository_dir}",
                shell_quote(archive_path)
            ));
        }
        Some(fetched) => {
            let options: CommitCheckoutOptions<'_> = CommitCheckoutOptions {
                repository_dir: repository_dir.as_str(),
                remote_url: fetched.remote_url.as_str(),
                commit: fetched.commit.as_str(),
                git_prefix: "",
                before_init_lines: &[],
            };
            lines.extend(commit_checkout_lines_of(&options));
        }
    }
    let this_unpack: &str = manifests.this_unpack.as_str();
    let last_unpack: &str = manifests.last_unpack.as_str();
    let changed_sources: &str = manifests.changed_sources.as_str();
    lines.push(format!("cd {repository_dir}"));
    lines.push(format!(
        "find . -path ./.git -prune -o -type f -printf '%P\\0' | xargs --null --no-run-if-empty sha256sum > {this_unpack}"
    ));
    lines.push(format!("if grep --quiet '^\\\\' {this_unpack}; then"));
    lines.push(format!(
        "  printf '%s\\n' \"RENTED-MACHINE: $(grep --count '^\\\\' {this_unpack}) file name(s) hold a backslash or a newline, which sha256sum writes escaped, so this call refused rather than compare the tree wrongly\" >&2"
    ));
    lines.push(String::from("  exit 1"));
    lines.push(String::from("fi"));
    lines.push(format!("if [ -s {last_unpack} ]; then"));
    lines.push(format!(
        "  awk '{CHANGED_SOURCES_AWK}' {last_unpack} {this_unpack} > {changed_sources}"
    ));
    lines.push(format!(
        "  while IFS= read -r changed_source; do touch -- \"$changed_source\"; done < {changed_sources}"
    ));
    lines.push(format!("  if [ -s {changed_sources} ]; then"));
    lines.push(format!(
        "    printf '%s\\n' \"{CHANGED_SOURCES_LINE_START}{CHANGED_SOURCES_SAID_BEFORE_THE_LIST}$(paste --serial --delimiters=', ' < {changed_sources}){CHANGED_SOURCES_SAID_AFTER_THE_LIST}\""
    ));
    lines.push(String::from("  else"));
    lines.push(format!(
        "    printf '%s\\n' {}",
        shell_quote(NOTHING_CHANGED_SAID)
    ));
    lines.push(String::from("  fi"));
    lines.push(String::from("else"));
    lines.push(String::from(
        "  find . -path ./.git -prune -o -type f -exec touch -- {} +",
    ));
    lines.push(format!(
        "  printf '%s\\n' {}",
        shell_quote(NO_EARLIER_TREE_SAID)
    ));
    lines.push(String::from("fi"));
    return lines;
}

/// The line that adopts this action's manifest after its cargo line ends zero.
pub fn tree_manifest_adoption_line_of(
    machine_root: &str,
    action: RentedAction,
) -> String {
    let manifests: TreeManifestFiles = tree_manifest_files_of(machine_root, action);
    return format!(
        "mv --force {} {}",
        manifests.this_unpack, manifests.last_unpack
    );
}

/// The guest script one action runs.
pub fn action_script_of(
    words: &[String],
    archive_path: &str,
    action: RentedAction,
    fetched_commit: Option<&crate::rented_commit_source::RentedFetchedCommit>,
) -> String {
    let mut lines: Vec<String> = vec![
        String::from("set -eu"),
        format!("export HOME={RENTED_ACCOUNT_HOME}"),
        format!("export CARGO_HOME={RENTED_ACCOUNT_HOME}/.cargo"),
        format!("export RUSTUP_HOME={RENTED_ACCOUNT_HOME}/.rustup"),
        format!("export PATH={RENTED_GIT_PREFIX}/bin:{RENTED_ACCOUNT_HOME}/.cargo/bin:$PATH"),
        format!("export CLI_GIT_OPENSSH_DIRECTORY={RENTED_OPENSSH_PREFIX}"),
        format!("export CLI_GIT_TEST_ROOT={RENTED_BTRFS_ROOT}"),
        String::from("export CLI_GIT_ZFS_ABSENT_ACKNOWLEDGED=1"),
    ];
    if action.is_test_action() {
        lines.push(String::from("export NEXTEST_SUCCESS_OUTPUT=final"));
    }
    lines.push(String::from("ulimit -n \"$(ulimit -Hn)\""));
    lines.push(format!("export CARGO_TARGET_DIR={RENTED_TARGET_DIR}"));
    lines.push(format!("mkdir --parents {RENTED_TARGET_DIR}"));
    lines.extend(tree_steps_lines_of(
        RENTED_MACHINE_ROOT,
        archive_path,
        action,
        fetched_commit,
    ));
    lines.push(format!("cd {RENTED_CRATE_DIR}"));
    lines.push(String::from("cargo fetch --locked"));
    lines.push(format!(": > {RENTED_MEMORY_SAMPLES_FILE}"));
    lines.push(format!(
        "( while :; do {MEMORY_SAMPLE_AWK}; sleep {MEMORY_SAMPLE_SECONDS}; done ) >> {RENTED_MEMORY_SAMPLES_FILE} &"
    ));
    lines.push(String::from("sampler_process=$!"));
    lines.push(String::from(
        "trap 'kill \"$sampler_process\" 2>/dev/null || true' EXIT",
    ));
    lines.push(action_words_line_of(words));
    if action == RentedAction::Check {
        lines.extend(sidecar_check_lines_of());
    }
    lines.push(tree_manifest_adoption_line_of(RENTED_MACHINE_ROOT, action));
    lines.push(String::new());
    return lines.join("\n");
}

/// The repository path constants exposed for checks of the action script.
pub fn action_script_paths() -> [&'static str; 4] {
    return [
        RENTED_REPOSITORY_DIR,
        RENTED_CRATE_DIR,
        RENTED_SIDECAR_DIR,
        RENTED_TARGET_DIR,
    ];
}
