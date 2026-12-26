//! What:
//! Shows a rule's warning as a desktop notification without the shell waiting for the desktop.
//! `check` starts this program once more,
//! as `before-enter post-notification`,
//! and answers at once.
//! That second process posts through the repository's notification crate and ends.
//! Why:
//! A full-screen program can hide the printed warning.
//! A person waits at the prompt while `check` runs,
//! a desktop can take seconds to answer or never do,
//! and a thread ends with its process,
//! so the waiting has to happen in a process that outlives the check.
//!
//! What bounds that process:
//! the crate ends each step on the bus after `DBUS_STEP_BOUND`,
//! and the process ends after `LONGEST_POSTING` whatever it is doing.
//! It holds none of the standard streams of the shell and nothing waits for it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function sendNotification(title: string, body: string): void; // starts the second process
//! function postNotification(title: string, body: string): void; // what that process runs
//! ```

/// Import the file functions.
/// What:
/// `fs` is the part of the standard library that reads,
/// writes and lists files.
/// Why:
/// The reason a notification could not be shown is written into a file,
/// because the process that finds it out has nowhere to print.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import what Unix adds to starting a program.
/// What:
/// `CommandExt` is a trait that adds the settings only Unix has,
/// among them `process_group`,
/// to `Command`.
/// Rust keeps it apart because Windows has no such groups.
/// Why:
/// The second process gets a group of its own,
/// so a Ctrl+C meant for the shell's group does not end it before it has posted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawn(name, words, { detached: true });
/// ```
use std::os::unix::process::CommandExt;

/// Import the way to start another program.
/// What:
/// `Command` describes a program,
/// its arguments and its variables,
/// and then starts it.
/// It never goes through a shell,
/// so no argument has to be quoted.
/// Why:
/// The process that posts is this program started once more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::Command;

/// Import the choice of where a started program reads and writes.
/// What:
/// `Stdio` says for each of the standard streams whether a started program shares ours,
/// talks to us through a pipe,
/// or gets none.
/// Why:
/// The second process gets none.
/// A hook reads the answer until the last program holding that stream lets go of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// spawn(name, words, { stdio: 'ignore' });
/// ```
use std::process::Stdio;

/// Import the length of time.
/// What:
/// `Duration` is a length of time with its unit built in.
/// Why:
/// The process that posts has a longest life.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a plain number of milliseconds.
/// ```
use std::time::Duration;

/// Import the one who posts.
/// What:
/// `Poster` of the repository's notification crate holds the connection to the desktop's notification service
/// and sends one notification over it,
/// ending every step after a stated time.
/// Why:
/// Posting,
/// its time limits and the channel are the crate's work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { postNotification } from '@monochromatic-dev/desktop-notification-core';
/// ```
use monochromatic_desktop_notification::Poster;

/// Import the wait for a thread that gives up.
/// What:
/// `join_within` waits for a thread to end,
/// but no longer than a stated time.
/// The standard library's own wait has no limit.
/// Why:
/// It is what ends a post that hangs somewhere the crate sets no limit,
/// as in reading a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await Promise.race([posting, sleep(longest)]);
/// ```
use monochromatic_desktop_notification::joining_no_longer_than::join_within;

/// Import the longest the creation of a channel waits.
/// What:
/// A length of time of the notification crate,
/// which exists on Linux only.
/// Why:
/// It is one of the waits that make up the life of the process that posts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CHANNEL_CREATION_BOUND } from '@monochromatic-dev/desktop-notification';
/// ```
#[cfg(target_os = "linux")]
use monochromatic_desktop_notification::linux::CHANNEL_CREATION_BOUND;

/// Import the longest one step on the bus may take.
/// What:
/// A length of time of the notification crate,
/// which exists on Linux only.
/// Why:
/// The other waits of the process that posts are steps on the bus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DBUS_STEP_BOUND } from '@monochromatic-dev/desktop-notification';
/// ```
#[cfg(target_os = "linux")]
use monochromatic_desktop_notification::linux::dbus_step_bound::DBUS_STEP_BOUND;

/// Import what a notification is made of.
/// What:
/// The types of the crate that say who posts and what is posted:
///
/// - `AppIdentity`:
///   the names this program introduces itself with.
/// - `Notice`:
///   one notification.
/// - `Channel`:
///   the kind of notification it is,
///   which the person can switch on and off.
/// - `Urgency`:
///   how much it asks for attention.
/// - `Sound`:
///   whether the desktop may play one.
/// - `Lifetime`:
///   who takes it away again.
/// - `AfterPress`:
///   what a press on a button does,
///   though this one has none.
///
/// Why:
/// The crate takes exactly these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Notice, Channel, Urgency } from '@monochromatic-dev/desktop-notification-core';
/// ```
use monochromatic_desktop_notification::notice::{
    AfterPress,
    AppIdentity,
    Channel,
    Lifetime,
    Notice,
    Sound,
    Urgency,
};

/// Where this program keeps what it has to remember.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { folderForRememberedThings } from './folder_for_remembered_things.ts';
/// ```
use crate::answering_the_shell_and_the_person::folder_for_remembered_things::folder_for_remembered_things;

/// What:
/// The word on the command line that makes this program post one notification.
/// `&str` is a borrowed piece of text,
/// here built into the program.
/// Why:
/// The side that starts the process and the side that reads the command line use the same word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const POST_NOTIFICATION_COMMAND = 'post-notification';
/// ```
pub const POST_NOTIFICATION_COMMAND: &str = "post-notification";

/// The name the notification shows in its header.
const APP_NAME: &str = "before-enter";

/// The name of the channel,
/// under which the desktop keeps the person's switches for these warnings.
const CHANNEL_NAME: &str = "monochromatic-shell-line-check";

/// The words System Settings lists the channel by.
const CHANNEL_TITLE: &str = "Shell line check";

/// The sentence System Settings shows for what the channel is.
const CHANNEL_DESCRIPTION: &str = "A warning about a line before it runs";

/// The file that holds why the last notification could not be shown.
/// Only the last one,
/// so it never grows.
const FAILURE_LOG: &str = "last-notification-failure.log";

/// What:
/// The longest the process that posts lives.
/// `saturating_mul` and `saturating_add` multiply and add,
/// and stop at the largest value instead of failing;
/// unlike `*` and `+` they can be used where a constant is made.
/// Why:
/// Connecting,
/// asking what the server can do and posting are a step each,
/// and creating the channel has a bound of its own.
/// The crate ends each of them by itself,
/// so only something hanging outside them reaches this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONGEST_POSTING = 3 * DBUS_STEP_BOUND + CHANNEL_CREATION_BOUND;
/// ```
#[cfg(target_os = "linux")]
const LONGEST_POSTING: Duration = DBUS_STEP_BOUND
    .saturating_mul(3)
    .saturating_add(CHANNEL_CREATION_BOUND);

/// The same on the other systems,
/// where the crate names no bound to read and ends each of its calls after three seconds itself.
#[cfg(not(target_os = "linux"))]
const LONGEST_POSTING: Duration = Duration::from_secs(12);

/// What:
/// Starts the process that posts the notification,
/// and returns at once.
/// Why:
/// The check runs for each submitted line,
/// and the person waits for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sendNotification(title: string, body: string): void
/// ```
pub fn send_notification(
    title: &str,
    body: &str,
) {
    // What:
    // `if let Err(error)` runs the block when starting failed.
    // `format!` builds a text with the failure in it, and `&` lends it.
    // Why:
    // A notification that cannot be shown never stops a check;
    // the reason is written down.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { startPoster(title, body); } catch (error) { writeDownFailure(title, `... ${error}`); }
    // ```
    if let Err(error) = start_poster(title, body) {
        write_down_failure(
            title,
            &format!("the process that posts could not be started: {error}"),
        );
    }
}

/// What:
/// Starts this program once more to post.
/// `std::io::Result<()>` is success without a value,
/// or the failure the system reported.
/// Why:
/// `?` can then hand either failure to the one caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startPoster(title: string, body: string): void // throws
/// ```
fn start_poster(
    title: &str,
    body: &str,
) -> std::io::Result<()> {
    // What:
    // `current_exe` is the path of the program that is running; `?` ends the function with its failure.
    // Why:
    // The second process is the same build of this program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = process.execPath;
    // ```
    let program = std::env::current_exe()?;
    // What:
    // `args` adds a list of words; `--` says that what follows are values and no options.
    // `Stdio::null()` gives no stream, and `process_group(0)` a group of its own.
    // `spawn` starts the program and comes back at once; the handle is dropped, so nobody waits.
    // Why:
    // The check ends now, and the system takes care of the process that goes on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // spawn(program, ['post-notification', '--', title, body], { stdio: 'ignore', detached: true }).unref();
    // ```
    Command::new(program)
        .args([POST_NOTIFICATION_COMMAND, "--", title, body])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()?;
    // `Ok(())` is success without a value.
    return Ok(());
}

/// What:
/// Posts one notification and ends within `LONGEST_POSTING`.
/// `String` is a text this function owns (its sibling `&str` only borrows one).
/// Why:
/// This is all the second process does.
/// The texts are owned because they move to the thread that posts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function postNotification(title: string, body: string): Promise<void>
/// ```
pub fn post_notification(
    title: String,
    body: String,
) {
    // `.clone()` copies the title: one copy moves to the thread, the other stays for the log.
    let title_for_the_log: String = title.clone();
    // What:
    // `thread::spawn` runs the block on a second thread; `move ||` is a function without arguments
    // that takes `title` and `body` with it.
    // Why:
    // This thread can then stop waiting for that one, which ends the process and the thread with it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const posting = (async () => { ... })();
    // ```
    let posting = std::thread::spawn(move || {
        let notice: Notice = warning_notice(title, body);
        // `mut` marks a value that changes: posting opens its connection.
        let mut poster: Poster = Poster::session(this_program());
        // `&notice` lends the notification, and `None` says it has no button to hear.
        if let Err(error) = poster.post(&notice, None) {
            // `.to_string()` words the crate's failure.
            write_down_failure(&notice.title, &error.to_string());
        }
    });
    // What:
    // `match` takes apart what the wait gave: `Some(Ok(()))` is a thread that ended,
    // `Some(Err(_))` one that ended in a panic, and `None` one that still runs.
    // Why:
    // The last two have not written why, so this thread does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = await Promise.race([posting, sleep(LONGEST_POSTING)]);
    // ```
    match join_within(posting, LONGEST_POSTING) {
        Some(Ok(())) => {}
        Some(Err(_)) => write_down_failure(&title_for_the_log, "posting ended in a panic"),
        None => write_down_failure(
            &title_for_the_log,
            &format!("posting did not end within {LONGEST_POSTING:?}"),
        ),
    }
}

/// What:
/// Who posts.
/// `String::new()` is an empty text and `None` is "nothing":
/// this program has no desktop file,
/// no icon and no identifier of another system.
/// Why:
/// The header shows the name,
/// as it did before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const identity = { appName: 'before-enter' };
/// ```
fn this_program() -> AppIdentity {
    return AppIdentity {
        windows_toast_body_scheme: None,
        bundle_identifier: String::new(),
        windows_app_user_model_id: String::new(),
        icon_file: None,
        desktop_entry: String::new(),
        // `.to_string()` makes an owned text of the built-in one.
        app_name: APP_NAME.to_string(),
        app_icon: String::new(),
    };
}

/// What:
/// The notification of one warning.
/// `Some(...)` says that a channel is there,
/// and `Vec::new()` is an empty list of buttons.
/// Why:
/// A warning pops up,
/// may make a sound and goes by itself,
/// and the person can set this kind apart from every other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notice = { title, body, channel: { name: 'monochromatic-shell-line-check', title: 'Shell line check' } };
/// ```
fn warning_notice(
    title: String,
    body: String,
) -> Notice {
    return Notice {
        title,
        body,
        urgency: Urgency::Normal,
        channel: Some(Channel {
            name: CHANNEL_NAME.to_string(),
            title: CHANNEL_TITLE.to_string(),
            description: CHANNEL_DESCRIPTION.to_string(),
            icon: String::new(),
            starts_without_pop_up: false,
        }),
        sound: Sound::Allowed,
        lifetime: Lifetime::GoesByItself,
        buttons: Vec::new(),
        after_press: AfterPress::Goes,
    };
}

/// What:
/// Writes why a notification could not be shown,
/// over what was written before.
/// Why:
/// The process that finds this out has no terminal,
/// and printing into the shell's would land on whatever the person is doing by then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeDownFailure(title: string, reason: string): void
/// ```
fn write_down_failure(
    title: &str,
    reason: &str,
) {
    // What:
    // `let Some(folder) = ... else` takes the folder, or leaves when there is none.
    // Why:
    // Without a home folder there is no place to write.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = folderForRememberedThings(); if (folder === undefined) return;
    // ```
    let Some(folder) = folder_for_remembered_things() else {
        return;
    };
    // What:
    // `is_ok()` is true when the folder is there now; `let _ =` leaves the result of writing unused.
    // `join` appends the file's name to the folder.
    // Why:
    // When this fails too there is nobody left to tell, and nothing else is harmed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { mkdirSync(folder, { recursive: true }); writeFileSync(join(folder, FAILURE_LOG), text); } catch {}
    // ```
    if fs::create_dir_all(&folder).is_ok() {
        let _ = fs::write(
            folder.join(FAILURE_LOG),
            format!("before-enter could not show the notification \"{title}\": {reason}\n"),
        );
    }
}
