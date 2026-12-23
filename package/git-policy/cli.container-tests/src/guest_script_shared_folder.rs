//! What:
//!  The guest shared-folder preparation step:
//!  the `mvm exec` argument words that make the folder,
//!  once per guest name,
//!  and the refusal that names a folder the machine did not make.
//! Why:
//!  A backend that mounts no share needs `/mnt/shared` made before any push;
//!  a failed preparation is named with the command,
//!  its status and what `mvm` answered,
//!  and a second push of one run must not hide that failure.
//!  Captured from `package/git-policy/cli/bin/mvm-guest-shared-folder.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { ensureTheGuestSharedFolder, forgetPreparedGuests } from './mvm-guest-shared-folder.ts';
//! ```

/// Import the backend words record whose folder-making command prepares the share and whose shared folder names it.
use crate::guest_script_backend_words::GuestScriptBackendWords;
/// Import the chosen guest record naming the guest the folder is prepared in and its log folder.
use crate::guest_script_chosen_run::GuestChosen;
/// Import the POSIX join helper so the folder command's log path is built the captured way.
use crate::guest_script_host_paths::join_posix;
/// Import the guest driver refusal type a failed folder preparation answers.
use crate::guest_script_refusal::GuestScriptRefusal;
/// Import the JavaScript-compatible trimmer so the `mvm` answer is compared as `trim()` leaves it.
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::text_operations_like_javascript::trim_javascript;
/// Import the hash set that remembers the guest names already prepared in this process.
use std::collections::HashSet;

/// The log the folder-making command writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHARED_FOLDER_LOG = 'guest-shared-folder.log';
/// ```
pub const SHARED_FOLDER_LOG: &str = "guest-shared-folder.log";

/// The guests a process has already prepared their shared folder for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepared = new Set<string>();
/// ```
#[derive(Debug, Default)]
pub struct PreparedGuests {
    /// The guest names whose preparation was started in this process.
    names: HashSet<String>,
}

/// Builds the empty prepared set,
/// clears it,
/// and adds and checks the guest names prepared in this process.
impl PreparedGuests {
    /// Empty preparation state,
    /// as a fresh process has.
    pub fn new() -> Self {
        return Self {
            names: HashSet::new(),
        };
    }

    /// Forget the guests prepared so far.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function forgetPreparedGuests(): void { prepared.clear(); }
    /// ```
    pub fn forget_prepared_guests(&mut self) {
        self.names.clear();
    }

    /// Whether one guest was already marked prepared.
    pub fn is_prepared(
        &self,
        name: &str,
    ) -> bool {
        return self.names.contains(name);
    }
}

/// The `mvm exec` argument words for the folder-making command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...backend.mvmArgumentWords, 'exec', chosen.name, '--', ...backend.rootWords, ...argumentWords];
/// ```
pub fn shared_folder_command_argument_words(
    backend: &GuestScriptBackendWords,
    name: &str,
    argument_words: &[String],
) -> Vec<String> {
    let mut words: Vec<String> = backend.mvm_argument_words.clone();
    words.push(String::from("exec"));
    words.push(name.to_owned());
    words.push(String::from("--"));
    words.extend(backend.root_words.iter().cloned());
    words.extend(argument_words.iter().cloned());
    return words;
}

/// The refusal for a folder the machine did not make.
///
/// The answer is trimmed with JavaScript's rules;
/// an answer of whitespace alone adds no `mvm said` part.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusal(...): string {
///   const answered = raw.trim();
///   return `mvm ${backendWords} exec ${name} -- ${refused} exited ${status}: the machine did not make ${backend.guestSharedFolder}, so no pushed file could reach it${answered.length === 0 ? '' : `; mvm said: ${answered}`}; '${name}' stands, so running the same command again is what a read the provider did not answer asks for`;
/// }
/// ```
pub fn shared_folder_refusal(
    backend: &GuestScriptBackendWords,
    command: &[String],
    name: &str,
    status: i32,
    answered: &str,
) -> String {
    let backend_words: String = backend.mvm_argument_words.join(" ");
    let mut refused_words: Vec<String> = backend.root_words.clone();
    refused_words.extend(command.iter().cloned());
    let refused: String = refused_words.join(" ");
    let trimmed: &str = trim_javascript(answered);
    let answer_part: String = if trimmed.is_empty() {
        String::new()
    } else {
        format!("; mvm said: {trimmed}")
    };
    return format!(
        "mvm {backend_words} exec {name} -- {refused} exited {status}: the machine did not make {}, so no pushed file could reach it{answer_part}; '{name}' stands, so running the same command again is what a read the provider did not answer asks for",
        backend.guest_shared_folder
    );
}

/// What the machine answered the folder-making command with.
///
/// A log that cannot be read answers empty text,
/// as a failed provider read does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function aGuestAnswer({ chosen }): Promise<string> {
///   const [read] = await Promise.allSettled([readLog({ path: join(chosen.logDir, SHARED_FOLDER_LOG) })]);
///   return read.status === 'fulfilled' ? read.value : '';
/// }
/// ```
pub fn shared_folder_answer(chosen: &GuestChosen) -> String {
    let path: String = join_posix(&[chosen.log_dir.clone(), String::from(SHARED_FOLDER_LOG)]);
    return match std::fs::read(&path) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(_) => String::new(),
    };
}

/// Make the folder a guest's pushed files land in,
/// once for the process.
///
/// A backend that mounts the folder makes nothing.
/// A guest is marked prepared before its command is started,
/// so a failed preparation stays failed for later pushes of the same process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function ensureTheGuestSharedFolder({ chosen, backend, run, said }): Promise<void> {
///   if (!backend.makesTheSharedFolder) return;
///   if (prepared.has(chosen.name)) return;
///   prepared.add(chosen.name);
///   const status = await run({ chosen, argumentWords: backend.makesTheSharedFolder, backend });
///   if (status !== 0) throw new Error(refusal);
/// }
/// ```
pub fn ensure_the_guest_shared_folder<Run, Said>(
    prepared: &mut PreparedGuests,
    backend: &GuestScriptBackendWords,
    name: &str,
    mut run: Run,
    mut said: Said,
) -> Result<(), GuestScriptRefusal>
where
    Run: FnMut(&[String]) -> i32,
    Said: FnMut() -> String,
{
    let Some(command) = backend.makes_the_shared_folder.as_ref() else {
        return Ok(());
    };
    if prepared.is_prepared(name) || backend.mounts_the_hosts_folder(name) {
        return Ok(());
    }
    prepared.names.insert(name.to_owned());
    let status: i32 = run(command.as_slice());
    if status == 0 {
        return Ok(());
    }
    let answered: String = said();
    let message: String =
        shared_folder_refusal(backend, command.as_slice(), name, status, &answered);
    return Err(GuestScriptRefusal::plain(message));
}

/// Sidecar tests for the guest shared-folder step.
#[cfg(test)]
#[path = "guest_script_shared_folder_tests.rs"]
mod tests;
