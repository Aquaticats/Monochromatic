//! What:
//!  Named guards and production conversions for the service contract controls.
//! Why:
//!  Tests call each guard with allowed and rejected fixtures and reuse the linked wrapper
//!  definitions instead of parsing Rust source text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const leaseMatches = (claimMs, libraryMs) => claimMs === libraryMs;
//! ```

/// Import the wrapper's claim lease.
/// What:
///     `CLAIM_LEASE` is the duration the service leaves a dead service's claim unreachable.
/// Why:
///     The scenario lease constant must equal this live production definition.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CLAIM_LEASE } from '../../cli/src/.../claim_time.rs';
/// ```
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::CLAIM_LEASE;

/// Import the wrapper's longest socket path bound.
/// What:
///     `LONGEST_SOCKET_PATH` is the largest path byte length one socket address accepts.
/// Why:
///     Every scenario socket path is checked against this live production bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LONGEST_SOCKET_PATH } from '../../cli/src/.../service_instance.rs';
/// ```
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::LONGEST_SOCKET_PATH;

/// Import the wrapper's service mode word decision.
/// What:
///     `is_service_start` chooses service mode from the leading arguments.
/// Why:
///     A changed or malformed word must be refused by the same consumption the release uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isServiceStart } from '../../cli/src/.../service_main.rs';
/// ```
use git_policy_cli::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_main::is_service_start;

/// Import the wrapper's service option reader.
/// What:
///     `service_options` returns the text options after the three service mode words.
/// Why:
///     The launcher arguments must be consumed by the same reader after dispatch accepts them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { serviceOptions } from '../../cli/src/.../service_main.rs';
/// ```
use git_policy_cli::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_main::service_options;

/// Import the e2e instance path byte view.
/// What:
///     `path_bytes` lends the exact OS bytes of a path.
/// Why:
///     Socket path length is counted in bytes,
/// matching the kernel's address field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pathBytes } from './concurrent-service-paths.ts';
/// ```
use git_policy_cli_e2e::concurrent_service_paths::path_bytes;

/// Import the owned OS string type.
/// What:
///     `OsString` owns an argument word the wrapper dispatch receives.
/// Why:
///     The production functions take OS arguments rather than UTF-8 strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node argv entries are plain strings; Rust keeps OS strings.
/// ```
use std::ffi::OsString;

/// Import a borrowed path view.
/// What:
///     `Path` borrows a filesystem path (siblings `PathBuf` owns and `str` is UTF-8 text).
/// Why:
///     The socket guard only measures the path bytes and never stores it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function socketPathFits(path: string): boolean
/// ```
use std::path::Path;

/// What:
///  Convert the wrapper's claim lease to whole milliseconds.
/// Why:
///  The scenario fixture and recovery budget are expressed in milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const leaseMs = Number(CLAIM_LEASE);
/// ```
pub(crate) fn library_claim_lease_milliseconds() -> u64 {
    // What: Convert the duration to unsigned 64-bit milliseconds.
    // Why: The wrapper lease fits this range and the scenario constants use u64.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Number(CLAIM_LEASE);
    // ```
    return match u64::try_from(CLAIM_LEASE.as_millis()) {
        Ok(value) => value,
        Err(_) => panic!("the wrapper claim lease fits u64 milliseconds"),
    };
}

/// What:
///  Decide whether the scenario lease equals the library lease.
/// Why:
///  The test can show allowed equality and a changed lease failing the same guard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leaseMatchesWrapper(claimMs: number, libraryMs: number): boolean { return claimMs === libraryMs; }
/// ```
pub(crate) fn lease_matches_wrapper(
    claim_lease_ms: u64,
    library_claim_lease_ms: u64,
) -> bool {
    // What: Compare the two millisecond counts.
    // Why: An increased wrapper lease must make the equality verdict false.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return claimLeaseMs === libraryClaimLeaseMs;
    // ```
    return claim_lease_ms == library_claim_lease_ms;
}

/// What:
///  Decide whether an instance name equals the wrapper's expected vector.
/// Why:
///  The test can show the vector accepted and a rewritten path rejected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function instanceNameMatches(expected: string, actual: string): boolean { return expected === actual; }
/// ```
pub(crate) fn instance_name_matches(
    expected: &str,
    actual: &str,
) -> bool {
    // What: Compare the two instance names.
    // Why: A changed path rewrites the instance and must change the verdict.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return expected === actual;
    // ```
    return expected == actual;
}

/// What:
///  Decide whether a socket path fits the wrapper's longest socket length.
/// Why:
///  Every catalog socket and one-byte-over control use the live production limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function socketPathFits(path: string): boolean { return Buffer.byteLength(path) <= LONGEST_SOCKET_PATH; }
/// ```
pub(crate) fn socket_path_fits_wrapper_limit(socket: &Path) -> bool {
    // What: Measure the path's exact OS bytes and compare with the production bound.
    // Why: The kernel refuses a name longer than this bound when it binds the socket.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return pathBytes(socket).length <= LONGEST_SOCKET_PATH;
    // ```
    return path_bytes(socket).len() <= LONGEST_SOCKET_PATH;
}

/// What:
///  Decide whether one service word list equals the expected list.
/// Why:
///  The control can show the production words matching and changed or malformed words failing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceWordsMatch(expected: string[], actual: string[]): boolean { return JSON.stringify(expected) === JSON.stringify(actual); }
/// ```
pub(crate) fn service_words_match(
    expected: &[&str],
    actual: &[&str],
) -> bool {
    // What: Compare the two borrowed word slices in order.
    // Why: A renamed or malformed word must change this verdict.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return expected.length === actual.length && expected.every((word, at) => word === actual[at]);
    // ```
    return expected == actual;
}

/// What:
///  Decide whether the wrapper dispatch accepts a list of mode words.
/// Why:
///  The release's own `is_service_start` consumption rejects changed and malformed lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dispatchAcceptsWords(words: string[]): boolean {
///   return isServiceStart(words.map((word) => word));
/// }
/// ```
pub(crate) fn dispatch_accepts_words(words: &[&str]) -> bool {
    // What: Convert the borrowed words into owned OS arguments.
    // Why: The production dispatch takes `&[OsString]` like the process argument vector.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arguments = words.map((word) => word);
    // ```
    let arguments: Vec<OsString> = words
        .iter()
        .map(|word| return OsString::from(*word))
        .collect();
    // What: Ask the production service mode decision about those arguments.
    // Why: A changed or malformed list must not select the service mode.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return isServiceStart(arguments);
    // ```
    return is_service_start(arguments.as_slice());
}

/// What:
///  Consume complete service arguments through dispatch and option reading.
/// Why:
///  The launcher arguments are checked through the same two production steps as the binary entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function consumedServiceOptions(args: string[]): string[] {
///   if (!isServiceStart(args)) throw new Error('arguments do not select the service mode');
///   return serviceOptions(args);
/// }
/// ```
pub(crate) fn consumed_service_options(arguments: &[String]) -> Result<Vec<String>, String> {
    // What: Convert every argument into an owned OS argument.
    // Why: The production dispatch and option reader consume OS arguments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handed = arguments.map((argument) => argument);
    // ```
    let handed: Vec<OsString> = arguments
        .iter()
        .map(|argument| return OsString::from(argument.as_str()))
        .collect();
    // What: Refuse arguments that do not select the service mode.
    // Why: The main entry calls the option reader only after the dispatch accepts the words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!isServiceStart(handed)) throw new Error('arguments do not select the service mode');
    // ```
    if !is_service_start(handed.as_slice()) {
        return Err(String::from("arguments do not select the service mode"));
    }
    // What: Read the trailing service options and report a non-text argument as refusal.
    // Why: The returned vector is the exact option list the service receives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return serviceOptions(handed);
    // ```
    return match service_options(handed.as_slice()) {
        Ok(options) => Ok(options),
        Err(word) => Err(format!(
            "an argument of the service is not text: {}",
            word.to_string_lossy()
        )),
    };
}
