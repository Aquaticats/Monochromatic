//! What:
//!  What this release does at the first service of another release a command meets:
//!  the earlier release's own files go,
//!  and the socket unit that holds this worktree's address is stopped through the manager's own client.
//! Why:
//!  An earlier release started the commit service from a unit,
//!  and the manager's socket unit owns `$XDG_RUNTIME_DIR/monochromatic-git-policy-cli/<instance>.sock`
//!  for as long as that unit is loaded.
//!  A wrapper that starts its own server cannot bind a name that unit holds,
//!  so a commit in the hours after an upgrade would be served by the old program for ever:
//!  the manager starts the old service on every connection,
//!  the client asks it to leave,
//!  it exits,
//!  and the manager starts it again on the next connection.
//!  Removing the unit *file* does not free the name:
//!  the manager keeps a loaded unit until it reads its units again,
//!  and a reload is what this design refuses to ask for.
//!  So two steps,
//! and the second is the one that matters:
//!  the files go (a plain unlink,
//! which lets a later reload of the manager's own forget them,
//! and costs nothing),
//!  and the worktree's socket units are stopped with the manager's own program,
//!  bounded,
//!  and only when the start was handed a manager of this session.
//!  A manager that cannot be asked,
//!  or is not this session's,
//!  leaves the old service serving:
//!  the commit is still made,
//!  the client says which release served it,
//!  and the next command tries again.
//!  Nothing here writes a unit file and nothing here asks for a reload.
//!  A machine that carries an earlier release's units retires the earlier single service here,
//!  before this release's service starts beside it,
//!  and that path is left exactly as it is:
//!  this file is every start's own answer now:
//!  the layer that provisioned a machine before a start existed is deleted.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // once, when this command met an earlier release's units and nothing of this build answered the address
//! unlink(join(runtimeUnitDir, 'cli-git@' + instance + '.socket'));
//! await bounded(() => systemctl('--user', 'stop', 'monochromatic-git-policy-cli@' + instance + '.socket'));
//! ```

/// What:
///  `Path` is a borrowed file path,
///  and `PathBuf` owns one.
/// Why:
///  Every path here is built from the runtime directory and handed to a removal that owns it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PathLike } from 'node:fs';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The tag every diagnostic of this file carries.
/// Why:
///  A person who reads one line about an earlier release's files can find the code that wrote it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TAG = 'serviceEarlierReleaseUnits';
/// ```
const TAG: &str = "serviceEarlierReleaseUnits";

/// What:
///  The pair of unit name spellings this release writes and the earlier releases wrote.
/// Why:
///  One service's pair is the earlier release's alone,
///  and this file names it through that pair instead of spelling the word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVICE_UNIT } from '../foundation/wrapper_names_old_and_new.js';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SERVICE_UNIT;
/// What:
///  The one connection a client makes,
///  the one line it reads,
///  and the three answers that read can come to.
/// Why:
///  Whether a service of this build answers the address is one connection and one line,
///  and the client's own reader is what makes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Heard, connect, listen } from './service_client_listen_and_ask_to_retire.js';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_client_listen_and_ask_to_retire::{
    Heard,
    connect,
    listen,
};
/// What:
///  The ending of a note's file name,
///  which is the same in both folders a note can stand in.
/// Why:
///  An earlier release's note and this release's note differ by their folder and not by their name,
///  so the ending is read from the module that writes notes and the folder from `service_instance.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NOTE_ENDING } from './service_files_of_a_stopped_instance_note_beside_socket.js';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_files_of_a_stopped_instance_note_beside_socket::NOTE_ENDING;
/// What:
///  The names an earlier release gave one worktree's units and its socket,
///  and the one socket file every worktree shared.
/// Why:
///  The names are the earlier release's,
///  and the instance inside them is this worktree's,
///  so the files this round removes are this worktree's own and never another worktree's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LEGACY_SOCKET_RELATIVE, earlierServiceUnitInstance, earlierSocketPath, earlierSocketUnitInstance } from './service_instance.js';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::{
    EARLIER_RELEASES_NOTES_FOLDER,
    LEGACY_SOCKET_RELATIVE,
    earlier_service_unit_instance,
    earlier_socket_path,
    earlier_socket_unit_instance,
};
/// What:
///  What one service says when it answers,
///  and the release this build announces.
/// Why:
///  The greeting carries the release that served it,
///  which is the one fact that tells a service this build keeps from one it replaces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RELEASE, ServiceMessage } from './service_protocol.js';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    RELEASE,
    ServiceMessage,
};
/// What:
///  Which of two release texts is the newer one.
/// Why:
///  A service of a newer release is a better program that is running,
///  so the address it answers is left alone;
///  the order is the client's own rule,
///  borrowed here and never respelled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compare } from './service_release_order.js';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::which_release_is_newer_and_whether_a_writer_holds_a_file_open::service_release_order::compare;
/// What:
///  Where a worktree's service listens:
///  a socket file,
///  or the kernel's own name for it.
/// Why:
///  The greeting question is asked of the address the start was handed,
///  and it never asks which kind it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Bind } from './service_server.js';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::Bind;
/// What:
/// What:
///  How long one greeting is read before the service at the address is a service this command cannot read.
/// Why:
///  A listener that greets nothing must cost one bound and never the command's whole wait,
///  and the number is the greeting's own constant and not one typed here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GREETING_READ } from './service_server_start_greeting.js';
/// ```
use crate::names_kept_from_the_earlier_release::talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left::service_server_start_greeting::GREETING_READ;
/// What:
///  Starting this worktree's service,
///  which is what was handed to this file:
/// the address,
///  the instance,
///  the runtime directory,
///  and the manager of this session the start may ask.
/// Why:
///  Everything the retirement decides comes from what the start already resolved,
///  so this file reads no environment of its own and a control hands in exactly what it pins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ServerToStart } from './service_server_start_what_a_start_needs.js';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_start_what_a_start_needs::ServerToStart;
/// What:
///  The folder the manager reads one instance's unit files from.
/// Why:
///  An earlier release wrote its units there,
/// and nothing outside the runtime directory is this command's to remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runtimeUnitDir } from './theEarlierReleasesUnitFilesAndTheirMarkers.js';
/// ```
use crate::names_kept_from_the_earlier_release::talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left::the_earlier_releases_unit_files_and_their_markers::runtime_unit_dir;
/// What:
///  Whether a unit file's text carries one of this program's markers,
///  and the removal that treats a file already gone as a removal someone else finished.
/// Why:
///  A file of the earlier release's name that carries no marker is somebody else's,
///  and this release never removes a file it did not write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { carriesOwnMarker, removeSettled } from './theEarlierReleasesUnitFilesAndTheirMarkers.js';
/// ```
use crate::names_kept_from_the_earlier_release::talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left::the_earlier_releases_unit_files_and_their_markers::{
    carries_own_marker,
    remove_settled,
};

/// What:
///  The one stop this release makes of an earlier release's socket units,
///  and the client it makes it with.
/// Why:
///  The asking is the stop module's business and the decision about who may be asked is this file's,
///  so the stop is read from one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { endAndReapOffThePath, stopClientOfThisSession, stopUnitsWith } from './service_server_earlier_release_units_the_stop.js';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_earlier_release_units_the_stop::{
    end_and_reap_off_the_path,
    stop_client_of_this_session,
    stop_units_with,
};

/// What:
///  The retirement of an earlier release,
/// for the start that is about to bind this worktree's address.
/// Why:
///   The order is the one that matters:
///  a file that is gone cannot be loaded again,
///  and the stop is what frees the address now,
///  before the start asks whether anything holds it.
///  Nothing at all happens on a machine where no earlier release left a file,
///  which is every start after the first one on a machine this release installed:
///  the files are read and nothing is asked,
///  and no child is started.
///  A service that answers the address with a release this build keeps is left serving,
///  and its files are left where they are:
///  that service is this release's own (or a newer one's),
///  and a command served by it removes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// retireTheEarlierRelease(server) // the paths removed, for the record
/// ```
pub(crate) fn retire_the_earlier_release(server: &ServerToStart) -> Vec<PathBuf> {
    // What: Nothing of an earlier release is there, so this function's whole answer is nothing.
    // Why:  An ordinary start on a machine this release installed pays a few file questions and no child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!anEarlierReleaseIsThere(server.runtimeDir, server.instance)) return [];
    // ```
    if !an_earlier_release_is_there(server.runtime_dir.as_path(), server.instance.as_str()) {
        return Vec::new();
    }
    // What: A service that greets with a release this build keeps is the better program and is left serving.
    // Why:  The address is held by this release or a newer one, so the units an earlier release left are no key to
    //       anything running, and removing them would be this command taking another program's files while it serves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (answeredByAReleaseThisBuildKeeps(server.address)) return [];
    // ```
    if a_service_this_build_keeps_answers(&server.address) {
        return Vec::new();
    }
    // What: The manager's own client is looked for only where the start was handed a manager of this session, and only on this path.
    // Why:  A stop is asked of the manager the start already proved is this session's own, and a machine with no such manager
    //       pays no search of the search path for a program it may not ask.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const client = stopClientOfThisSession(server.manager);
    // ```
    let client: Option<PathBuf> = stop_client_of_this_session(server.manager.as_deref());
    return retire_earlier_units(
        server.runtime_dir.as_path(),
        server.instance.as_str(),
        client.as_deref(),
    );
}

/// What:
///  Removes what this program wrote of an earlier release,
///  and asks `stop_client` to stop the socket units of this worktree.
/// Why:
///   `stop_client` is the caller's answer about whether a manager of this session may be asked at all
///  (`retire_the_earlier_release`),
/// so this function asks nothing of a manager it was not handed,
///  which is what keeps a command given a runtime directory of its own out of the account's manager (issue 6293).
///  What goes is what this program is shown to have written:
///  a unit file whose text carries one of its markers,
///  the enabling links it made,
///  the socket files its units left,
///  and the earlier release's note of this one instance,
///  which stands in the folder that release's own unit text names and not beside this release's socket.
///  Everything else in those folders stays,
///  and is named in a line when a removal was refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// retireEarlierUnits(runtimeDir, instance, client) // [...removed, ...]
/// ```
pub(crate) fn retire_earlier_units(
    runtime_dir: &Path,
    instance: &str,
    stop_client: Option<&Path>,
) -> Vec<PathBuf> {
    // What: The unit files this program wrote under the earlier names, and nothing of the same name it did not write.
    // Why:  A file of one of these names that carries no marker is a person's or another program's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ours = earlierUnitFiles(runtimeDir, instance);
    // ```
    let ours: Vec<PathBuf> = earlier_unit_files(runtime_dir, instance);
    // What: The socket files the earlier release's units left, which stay behind when a unit stops.
    // Why:  A file that stays behind says nothing about whether the unit runs, and a socket file nothing listens at is what
    //       this program wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sockets = earlierSocketFiles(runtimeDir, instance).filter(existsSync);
    // ```
    let mut sockets: Vec<PathBuf> = Vec::new();
    for path in earlier_socket_files(runtime_dir, instance) {
        if path.exists() {
            sockets.push(path);
        }
    }
    // What: Nothing of the files this program wrote is there, so nothing is removed.
    // Why:  This is the ordinary start, and the one case a control names: a runtime directory without an earlier release does nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ours.length === 0 && sockets.length === 0) return [];
    // ```
    if ours.is_empty() && sockets.is_empty() {
        return Vec::new();
    }
    // What: The removal runs from the unit files through the links, the socket files and the earlier release's note of this instance.
    // Why:  The links and the note are files that release wrote beside its units, and a file that is gone cannot be loaded again.
    //       This release's own note is not among them: it stands beside this release's socket, which this release writes and reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removed = removeWhatThisProgramWrote([...ours, ...earlierLinks(runtimeDir, instance), ...sockets, ...theEarlierReleasesNote(runtimeDir, instance)]);
    // ```
    let removed: Vec<PathBuf> = remove_what_this_program_wrote(
        ours.into_iter()
            .chain(earlier_links(runtime_dir, instance))
            .chain(sockets)
            .chain(the_earlier_releases_note_of_this_instance(
                runtime_dir,
                instance,
            ))
            .collect(),
    );
    // What: The manager that is this session's own is asked to stop the socket units of this worktree, under one bound.
    // Why:  A loaded socket unit keeps the name bound, so the stop is what makes the address free now;
    //       a stop that is not asked leaves the files gone and the old service serving, and the next command tries again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (client) stopUnitsWith(client, instance, endAndReap); // the units the manager reported stopped
    // ```
    if let Some(client) = stop_client {
        let _stopped: Vec<String> =
            stop_units_with(client, instance, Box::new(end_and_reap_off_the_path));
    }
    return removed;
}

/// What:
///  Whether an earlier release left a unit file,
/// a socket file or an enabling link of this worktree's names.
/// Why:
///   It is the one question that decides whether the retirement reads further,
///  so the ordinary start pays a handful of file questions and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// anEarlierReleaseIsThere(dir, instance) // any of the names exists
/// ```
fn an_earlier_release_is_there(
    runtime_dir: &Path,
    instance: &str,
) -> bool {
    let names: Vec<String> = earlier_unit_names(instance);
    let directory: PathBuf = runtime_unit_dir(runtime_dir);
    for name in &names {
        if directory.join(name).exists() {
            return true;
        }
    }
    for path in earlier_socket_files(runtime_dir, instance) {
        if path.exists() {
            return true;
        }
    }
    for path in earlier_links(runtime_dir, instance) {
        if path.exists() {
            return true;
        }
    }
    return false;
}

/// What:
///  The unit file names an earlier release gave one worktree,
///  and the pair it gave the account's one service.
/// Why:
///  They are the four names whose files this file may remove and whose socket units it may stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// earlierUnitNames('3f9a') // ['cli-git@3f9a.socket', 'cli-git@3f9a.service', 'cli-git.socket', 'cli-git.service']
/// ```
fn earlier_unit_names(instance: &str) -> Vec<String> {
    return vec![
        earlier_socket_unit_instance(instance),
        earlier_service_unit_instance(instance),
        format!("{}.socket", SERVICE_UNIT.earlier),
        format!("{}.service", SERVICE_UNIT.earlier),
    ];
}

/// What:
///  The unit files among those names that carry one of this program's markers.
/// Why:
///  Only a file this program wrote is this command's to remove,
///  and the earlier releases' own unit texts carry the markers of the time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// earlierUnitFiles(dir, instance) // the marked ones, as paths
/// ```
fn earlier_unit_files(
    runtime_dir: &Path,
    instance: &str,
) -> Vec<PathBuf> {
    let directory: PathBuf = runtime_unit_dir(runtime_dir);
    let mut marked: Vec<PathBuf> = Vec::new();
    for name in earlier_unit_names(instance) {
        let path: PathBuf = directory.join(name);
        if !path.exists() {
            continue;
        }
        // What: A file's text is read through a path that is a plain file, and anything else is left alone.
        // Why:  A folder or a pipe of a unit's name is not a unit text this program wrote.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (statSync(path).isFile() && carriesOwnMarker(readFileSync(path, 'utf8'))) marked.push(path);
        // ```
        if let Ok(text) = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(&path)
            && carries_own_marker(text.as_str())
        {
            marked.push(path);
        }
    }
    return marked;
}

/// What:
///  The enabling links an earlier release made for its socket units,
///  under the folder the manager reads links from.
/// Why:
///   A link whose target this file just removed is a dangling entry the manager logs an error about at its next start,
///  and the link is this program's own by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// earlierLinks(dir, instance) // [...sockets.target.wants/<name>]
/// ```
fn earlier_links(
    runtime_dir: &Path,
    instance: &str,
) -> Vec<PathBuf> {
    let mut links: Vec<PathBuf> = Vec::new();
    for name in [
        earlier_socket_unit_instance(instance),
        format!("{}.socket", SERVICE_UNIT.earlier),
    ] {
        links.push(
            runtime_unit_dir(runtime_dir)
                .join("sockets.target.wants")
                .join(name),
        );
    }
    return links;
}

/// What:
///  The socket files the earlier release's units leave behind,
///  one per instance and the one every worktree shared.
/// Why:
///  A socket unit's file stays when the unit stops (measured with a throwaway unit),
///  so a file of this name is this program's even when nothing listens there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// earlierSocketFiles(dir, instance) // [join(dir, 'cli-git', instance + '.sock'), join(dir, 'cli-git/service.sock')]
/// ```
fn earlier_socket_files(
    runtime_dir: &Path,
    instance: &str,
) -> Vec<PathBuf> {
    return vec![
        earlier_socket_path(runtime_dir, instance),
        runtime_dir.join(LEGACY_SOCKET_RELATIVE),
    ];
}

/// What:
///  The path of the note an earlier release left for this instance:
///  `<runtime>/systemd/user/monochromatic-git-policy-cli-worktree-notes/<instance>.git-dir`.
/// Why:
///  The releases before this one kept their notes in the folder their unit text names,
///  under the manager's unit directory (`service_instance.rs`'s `EARLIER_RELEASES_NOTES_FOLDER`),
///  and this release keeps its own beside the instance's socket
///  (`service_files_of_a_stopped_instance_note_beside_socket.rs`'s `note_path`).
///  The two notes carry the same file name and stand in different folders,
///  so the path is built from the earlier releases' folder and never from `note_path`:
///  a removal that reached `note_path` would take this release's own note
///  and leave the earlier release's where it stands (round ag moved this release's note,
///  and the merge of that round is why this path is spelled here).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// earlierNotePath('/run/user/1000', '3f9a') // '/run/user/1000/systemd/user/monochromatic-git-policy-cli-worktree-notes/3f9a.git-dir'
/// ```
fn earlier_note_path(
    runtime_dir: &Path,
    instance: &str,
) -> PathBuf {
    return runtime_unit_dir(runtime_dir)
        .join(EARLIER_RELEASES_NOTES_FOLDER)
        .join(format!("{instance}{NOTE_ENDING}"));
}

/// What:
///  The earlier release's note of this instance,
///  when that folder holds one whose name and text say it is this program's.
/// Why:
///  The note is the one record of whose service of that release the folder names,
///  so it goes with the files it was written beside,
///  and this release's own note is left where it is because this release writes and reads it.
///  A person's file of a note's name and their own text stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theEarlierReleasesNoteOfThisInstance(dir, instance) // [earlierNotePath] | []
/// ```
fn the_earlier_releases_note_of_this_instance(
    runtime_dir: &Path,
    instance: &str,
) -> Vec<PathBuf> {
    let path: PathBuf = earlier_note_path(runtime_dir, instance);
    // What: The note's text is read and held against the two forms this program writes: the bytes after `gitdirHex=`, or one absolute path.
    // Why:  A name alone is not proof: a person's file may sit under a note's name in that folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readFileSync(path, 'utf8'); return isAGitDirectoryRecord(text) ? [path] : [];
    // ```
    let Ok(text) = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(&path) else {
        return Vec::new();
    };
    return if is_a_git_directory_record(text.as_str()) {
        vec![path]
    } else {
        Vec::new()
    };
}

/// What:
///  Whether a note's text says which worktree the note belongs to:
///  the bytes of the Git directory as hexadecimal after `gitdirHex=`,
///  or,
/// as the release before that wrote it,
/// the path itself.
/// Why:
///  The text is what makes a file with a note's name this program's,
///  so a file of that name holding a person's text is left where it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isAGitDirectoryRecord('gitdirHex=2f7265706f2f2e676974') // true
/// ```
fn is_a_git_directory_record(text: &str) -> bool {
    let without_the_line_feed: &str = text.strip_suffix('\n').unwrap_or(text);
    if let Some(hexadecimal) = without_the_line_feed
        .strip_prefix(crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::GITDIR_HEX_PREFIX)
    {
        if hexadecimal.is_empty() || hexadecimal.len() % 2 != 0 {
            return false;
        }
        for byte in hexadecimal.bytes() {
            if !byte.is_ascii_hexdigit() {
                return false;
            }
        }
        return true;
    }
    // One absolute path and nothing after it: a worktree's Git directory as the release before the bytes wrote it.
    return without_the_line_feed.starts_with('/')
        && !without_the_line_feed.contains('\0')
        && !without_the_line_feed.contains('\n')
        && without_the_line_feed.len() < 4096;
}

/// What:
///  Removes each of these paths,
///  and answers the ones that went.
/// Why:
///   Several commands retire at once without any lock,
///  so two of them can read the same owned file and both remove it:
///  the second one's removal finds nothing,
///  and the cleanup it wanted is done.
///  A removal that is refused for another reason is named and never fails a commit:
///  a leftover file of an earlier release costs the next command a try,
/// and a commit nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const path of paths) { if (rmSettled(path).ok) removed.push(path); else warn(TAG, path + ' cannot be removed'); }
/// ```
fn remove_what_this_program_wrote(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut removed: Vec<PathBuf> = Vec::new();
    for path in paths {
        match remove_settled(path.as_path()) {
            Ok(()) => removed.push(path),
            Err(_refused) => crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn(
                TAG,
                format!(
                    "{} is a file of an earlier release and could not be removed, so the next command meets it again",
                    path.display()
                )
                .as_str(),
            ),
        }
    }
    return removed;
}

/// What:
///  Whether a service that answers this address is one this build keeps:
///  a greeting whose release is at least as new as this build's.
/// Why:
///   A service of a newer release is the better program and it is running,
///  so its files are left alone and its address is not taken from it
///  (`service_release_order.rs`).
///  A greeting this build cannot order is not proven newer,
/// and the old answer stands:
///  the service is asked to leave.
///  Silence is a unit whose program is gone,
/// which is the state this file is here for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// answeredByAReleaseThisBuildKeeps(address) // connect, read one greeting, compare its release with ours
/// ```
fn a_service_this_build_keeps_answers(address: &Bind) -> bool {
    // What: A connection that is refused is an address nobody holds, so nothing is kept and the retirement goes on.
    // Why:  The state to mend is the earlier release's files with nothing of this build answering.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let stream; try { stream = connect(address); } catch { return false; }
    // ```
    let Ok(stream) = connect(address) else {
        return false;
    };
    // What: `set_read_timeout` bounds the one line read below, and its answer is not read.
    // Why:  A listener that greets nothing must cost one bound and not the command's whole wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // stream.setTimeout(GREETING_READ);
    // ```
    let _bounded: std::io::Result<()> = stream.set_read_timeout(Some(GREETING_READ));
    let mut reader: std::io::BufReader<std::os::unix::net::UnixStream> =
        std::io::BufReader::new(stream);
    // What: The one line read is the greeting, and a message that is not a greeting is not a service this build keeps.
    // Why:  Only `Welcome` carries the release, and anything else at this address answers nothing a commit can use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const heard = listen(reader); if (heard.kind !== 'message' || heard.message.kind !== 'welcome') return false;
    // ```
    let Heard::Message(ServiceMessage::Welcome {
        release,
        ..
    }) = listen(&mut reader)
    else {
        return false;
    };
    // What: A greeting with no release is a service of a release that never announced one, which is older than every release this build knows.
    // Why:  Protocol 4's service answers that way, and it is exactly the program an upgrade replaced.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const theirs = release; if (theirs === undefined) return false;
    // ```
    let Some(theirs) = release else {
        return false;
    };
    // What: The two texts are ordered by the client's own rule, and only "at least as new" keeps the service.
    // Why:  A text this build cannot order is not proven newer, and the old answer (replace it) stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const order = compare(theirs, RELEASE); return order === 'greater' || order === 'equal';
    // ```
    return matches!(
        compare(theirs.as_str(), RELEASE),
        Some(std::cmp::Ordering::Greater | std::cmp::Ordering::Equal)
    );
}

/// Controls of the earlier release's units stay out of the release executable.
#[cfg(test)]
#[path = "service_server_earlier_release_units_tests.rs"]
mod tests;
