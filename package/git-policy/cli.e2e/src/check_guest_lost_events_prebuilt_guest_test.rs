//! What:
//!  Checks one trusted native test archive and installs its selected
//!  executable in a disposable ZED guest.
//! Why:
//!  The lost-event driver needs the exact zedlet and judge test names and one
//!  digest to tie the transferred copy to the file checked on the host.

use crate::check_guest_adoption_backend::AdoptionGuestTarget;
use crate::check_guest_adoption_detached::guest_script;
use crate::check_guest_lost_events_fixture::{
    JUDGE_TEST,
    ZEDLET_TEST,
    resolved_against,
};
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes;
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::ensure_guest_shared_folder;
use git_policy_cli_container_tests::guest_execution_host_command::host;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_execution_step_commands::read_log;
use git_policy_cli_container_tests::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
use git_policy_cli_container_tests::guest_options_guest_facts::GuestLogFolder;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use std::path::{
    Path,
    PathBuf,
};

/// The file to transfer and the digest the guest must verify before
/// executing it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GuestTest {
    /// Absolute path inside a private extraction directory.
    pub path: String,
    /// Hex digest of that file's bytes.
    pub digest: String,
}

/// Accept ordinary names in Cargo target paths.
fn is_target_part(part: &str) -> bool {
    // Empty, current and parent segments cannot be extracted literally.
    if part.is_empty() || part == "." || part == ".." {
        return false;
    }
    for character in part.chars() {
        // Only letters, digits, underscore, dot and hyphen are ordinary.
        let ordinary: bool = character.is_ascii_alphanumeric()
            || character == '_'
            || character == '.'
            || character == '-';
        if !ordinary {
            return false;
        }
    }
    return true;
}

/// Whether one text is a nonempty lowercase hexadecimal word.
fn is_lowercase_hex(digits: &str) -> bool {
    // Empty text names no digest.
    if digits.is_empty() {
        return false;
    }
    for digit in digits.chars() {
        // Only the lowercase hex digits are accepted.
        if !digit.is_ascii_digit() && !('a'..='f').contains(&digit) {
            return false;
        }
    }
    return true;
}

/// Whether one literal file name is Cargo's native binary test target.
fn is_native_binary(file: &str) -> bool {
    // The prefix separates the target from similarly named siblings.
    let prefix: &str = "native_binary-";
    if !file.starts_with(prefix) {
        return false;
    }
    // The suffix after the prefix is a nonempty lowercase hex digest.
    let suffix: &str = &file[prefix.len()..];
    return is_lowercase_hex(suffix);
}

/// Select one test executable from the archive's listing.
fn binary_member(listing: &str) -> Result<String, GuestScriptRefusal> {
    // Both Cargo layouts end in the same test target name.
    let mut matches: Vec<String> = Vec::new();
    for line in listing.split('\n') {
        // Every path segment must be a literal ordinary name.
        let parts: Vec<&str> = line.split('/').collect();
        // A member starts under target and has an ordinary final target name.
        let starts_under_target: bool = parts.first().copied() == Some("target");
        let ordinary_parts: bool = parts.iter().all(|part| return is_target_part(part));
        let final_is_target: bool = match parts.last() {
            Some(last) => is_native_binary(last),
            None => false,
        };
        if starts_under_target && ordinary_parts && final_is_target {
            matches.push(line.to_owned());
        }
    }
    if matches.len() != 1 {
        return Err(GuestScriptRefusal::guest_driver(format!(
            "Expected one native_binary test executable under target in the test archive, found {}. Supply a trusted build with --test-archive.",
            matches.len()
        )));
    }
    return match matches.first() {
        Some(found) => Ok(found.clone()),
        None => Err(GuestScriptRefusal::guest_driver(String::from(
            "Expected one native_binary test executable under target in the test archive, found 0. Supply a trusted build with --test-archive.",
        ))),
    };
}

/// Resolve one path against the working directory and normalize it lexically.
fn resolve_from_working_directory(input: &str) -> Result<String, GuestScriptRefusal> {
    // An absolute input resolves against the filesystem root as itself.
    let given: &Path = Path::new(input);
    if given.is_absolute() {
        return Ok(resolved_against(Path::new(""), input));
    }
    // A relative input resolves against this process's working directory.
    let working: PathBuf = std::env::current_dir()
        .map_err(|error| return GuestScriptRefusal::plain(error.to_string()))?;
    return Ok(resolved_against(working.as_path(), input));
}

/// Check both test selectors and remember the exact bytes to push.
pub fn check_guest_test<Runner: ProgramRunner>(
    runner: &mut Runner,
    chosen: &GuestChosen,
    archive: &str,
    directory: &str,
) -> Result<GuestTest, GuestScriptRefusal> {
    // An absolute archive word keeps tar from reading a colon as a remote host.
    let source: String = resolve_from_working_directory(archive)?;
    let log_folder: GuestLogFolder = GuestLogFolder {
        log_dir: chosen.log_dir.clone(),
    };
    // The listing step names every member without unpacking any of them.
    let list_words: Vec<String> = vec![
        String::from("--list"),
        String::from("--force-local"),
        String::from("--file"),
        source.clone(),
    ];
    host(
        runner,
        &log_folder,
        "tar",
        list_words.as_slice(),
        "native-test-archive.log",
        HOST_COMMAND_TIMEOUT_MS,
    )?;
    // The selected member is the sole native binary test under target.
    let listing_path: String =
        join_posix(&[chosen.log_dir.clone(), String::from("native-test-archive.log")]);
    let listing: String = read_log(listing_path.as_str())?;
    let member: String = binary_member(listing.as_str())?;
    // Extract only that one literal member into this run's private folder.
    let extract_words: Vec<String> = vec![
        String::from("--extract"),
        String::from("--force-local"),
        String::from("--no-same-owner"),
        String::from("--no-same-permissions"),
        String::from("--file"),
        source.clone(),
        String::from("--directory"),
        directory.to_owned(),
        String::from("--"),
        member.clone(),
    ];
    host(
        runner,
        &log_folder,
        "tar",
        extract_words.as_slice(),
        "unpack-native-test.log",
        HOST_COMMAND_TIMEOUT_MS,
    )?;
    // The archive member must be a regular file of its own.
    let directory_absolute: String = resolve_from_working_directory(directory)?;
    let path: String = resolved_against(
        Path::new(directory_absolute.as_str()),
        member.as_str(),
    );
    let metadata = match std::fs::symlink_metadata(path.as_str()) {
        Ok(found) => found,
        Err(error) => return Err(GuestScriptRefusal::plain(error.to_string())),
    };
    if !metadata.is_file() {
        return Err(GuestScriptRefusal::guest_driver(format!(
            "The test archive member {member} is not a regular file."
        )));
    }
    // The selected executable lists the exact test names it holds.
    let name_words: Vec<String> = vec![
        String::from("--list"),
        String::from("--exact"),
        String::from(ZEDLET_TEST),
        String::from(JUDGE_TEST),
    ];
    host(
        runner,
        &log_folder,
        path.as_str(),
        name_words.as_slice(),
        "guest-test-names.log",
        HOST_COMMAND_TIMEOUT_MS,
    )?;
    // Full lines prevent a longer sibling name from satisfying the check.
    let names_path: String =
        join_posix(&[chosen.log_dir.clone(), String::from("guest-test-names.log")]);
    let names: String = read_log(names_path.as_str())?;
    let lines: Vec<&str> = names.split('\n').collect();
    for test in [ZEDLET_TEST, JUDGE_TEST] {
        // The exact list output line has the `: test` suffix.
        let expected: String = format!("{test}: test");
        if !lines.contains(&expected.as_str()) {
            return Err(GuestScriptRefusal::guest_driver(format!(
                "{source} lacks {test}. Supply the current native test build with --test-archive."
            )));
        }
    }
    // The linked wrapper's SHA-256 and hex encoder compute the digest.
    let bytes: Vec<u8> =
        std::fs::read(path.as_str()).map_err(|error| return GuestScriptRefusal::plain(error.to_string()))?;
    let digest: String = hexadecimal_of_bytes(&sha256(bytes.as_slice()));
    return Ok(GuestTest {
        path,
        digest,
    });
}

/// Deliver only one verified test executable and check its installed copy.
pub fn install_guest_test<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
    binary: &GuestTest,
) -> Result<(), GuestScriptRefusal> {
    // The digest is also the name shared by upload and installation.
    if !is_lowercase_hex(binary.digest.as_str()) {
        return Err(GuestScriptRefusal::guest_driver(String::from(
            "Expected a lowercase hex digest for the guest test.",
        )));
    }
    let name: String = format!("zed-test-{}", binary.digest);
    // A backend without a mounted share makes the shared folder once.
    ensure_guest_shared_folder(runner, prepared, &target.backend, chosen)?;
    let log_folder: GuestLogFolder = GuestLogFolder {
        log_dir: chosen.log_dir.clone(),
    };
    // Push the checked host file into the guest's shared folder.
    let mut push_words: Vec<String> = target.backend.mvm_argument_words.clone();
    push_words.push(String::from("push"));
    push_words.push(chosen.name.clone());
    push_words.push(binary.path.clone());
    push_words.push(target.backend.push_destination_of(name.as_str()));
    host(
        runner,
        &log_folder,
        "mvm",
        push_words.as_slice(),
        "push-zed-test.log",
        HOST_COMMAND_TIMEOUT_MS,
    )?;
    // Install the copy under the fixture path and check its digest.
    let script: String = [
        String::from("set -eu"),
        String::from("mkdir --mode=0755 /opt/lost-events"),
        String::from("cd /opt/lost-events"),
        format!(
            "install --mode=0755 {}/{} native_binary",
            target.backend.guest_shared_folder, name
        ),
        format!("echo '{}  native_binary' | sha256sum --check", binary.digest),
        String::from("echo /opt/lost-events/native_binary > binary"),
    ]
    .join("\n");
    let _printed: String = guest_script(
        runner,
        target,
        chosen,
        script.as_str(),
        "install-zed-test.log",
        HOST_COMMAND_TIMEOUT_MS,
    )?;
    return Ok(());
}
