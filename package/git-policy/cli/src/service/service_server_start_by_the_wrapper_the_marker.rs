//! What:
//!  The right of one command to start one worktree's commit service,
//!  held as a marker that is published once and whole.
//! Why:
//!   Two commands that both find nothing at the service's address must not both start one:
//!  the loser would exit on an address that is already bound,
//!  after writing its own log and paying its own start.
//!  The coordination is one exclusive publication,
//!  which the kernel grants to exactly one process:
//!  the starter marker is made whole in a private file and published with one `link`,
//!  so a command that reads it always reads a name and never half of one,
//!  and it names its owner by process birth identity,
//!  so a marker a killed command left is recognised as nobody's and taken over,
//!  and no lock is taken and no command ever waits on a lock.
//!  The address itself stays the ownership:
//!  a leaked marker costs a duplicated start and never two servers,
//!  because binding an address is one process's at a time,
//!  so only one bind succeeds.
//!  A marker is removed only while it still holds the text the command that published it wrote,
//!  so a start that ends never removes the right another command holds.
//!  The start this right guards,
//!  and the only caller of what this file holds,
//!  is `service_server_start_by_the_wrapper.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const marker = takeStarterMarker(path); // { path, content } | undefined | throw
//! ```

/// `read_plain_text` reads a file that is already there as text,
/// and a marker it cannot read names nobody.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
/// `current_birth_identity` is this process's birth,
/// and `process_birth_identity` says whether a process number still names the process that wrote a marker.
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::{
    current_birth_identity,
    process_birth_identity,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  How many detached starts one command makes when the service it started ends before it greets.
/// Why:
///   A second service killed in the same command is a state a third start does not change,
///  and a loop that started one for ever would be a command that never ends;
///  two cover a service killed while the replacement started,
///  which is what a service manager's restart used to do.
pub(super) const STARTS_PER_COMMAND: usize = 2;
/// What:
///  The right of one command to start one worktree's service,
///  held as a file only the kernel can publish once,
///  whole.
/// Why:
///   The file's content names its owner by process birth identity,
///  so a marker whose owner is gone is nobody's,
///  and taking it needs no lock and no wait.
///  It is published complete and never written through its own name:
///  a marker that appears empty to a second command is one that command reads as nobody's,
///  and removes while the first is still starting.
///  It is also removed only by the command whose own text it holds,
///  for the same reason.
///
/// `take` gives nothing when another live command holds the marker,
///  and an error when the marker could not be created at all.
pub(super) struct StarterMarker {
    /// The file to remove when this command's start is over.
    path: PathBuf,
    /// What:
    ///  The exact text this command published into it.
    /// Why:
    ///  The marker is removed only while it still holds this text,
    ///  so a start that ends never removes a marker another command holds.
    content: String,
}

/// Distinguishes the private files one process publishes markers through at the same instant.
static MARKER_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// A name beside `path` that no other publication can have:
/// the marker's own name,
/// this process,
/// the clock and a counter.
fn a_private_name_beside(path: &Path) -> PathBuf {
    let unique: u64 = MARKER_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let nanos: u128 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            return elapsed.as_nanos();
        })
        .unwrap_or(0);
    let name: String = format!(
        ".{}.{}.{nanos}.{unique}",
        path.file_name()
            .map(std::ffi::OsStr::to_string_lossy)
            .unwrap_or_default(),
        std::process::id()
    );
    return path.with_file_name(name);
}

/// What:
///  Makes the marker whole in a private file and publishes it under its own name with one `link`,
///  which the kernel grants to one process.
/// Why:
///   A reader then sees a marker that names its owner or no marker at all,
///  never a marker that names nobody because its owner has not written yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write(private, content); link(private, path); rm(private) // AlreadyExists when another command holds the marker
/// ```
fn publish_a_whole_marker(
    path: &Path,
    content: &str,
    before_the_publish: &mut dyn FnMut(),
) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let private: PathBuf = a_private_name_beside(path);
    let written: std::io::Result<()> = (|| {
        let mut file: std::fs::File = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&private)?;
        return file.write_all(content.as_bytes());
    })();
    if let Err(error) = written {
        let _removed: std::io::Result<()> = std::fs::remove_file(&private);
        return Err(error);
    }
    // The call a control may hold a second command at, between the marker's making and its publication.
    before_the_publish();
    let linked: std::io::Result<()> = std::fs::hard_link(&private, path);
    let _removed: std::io::Result<()> = std::fs::remove_file(&private);
    return linked;
}

/// What one attempt to take a marker another command left ended in.
/// Why:
///  A marker that names nobody is taken away and the publication tried again;
///  one that names a live command is that command's,
/// and this one stops.
enum Taken {
    /// The marker named nobody,
    /// and it is gone now.
    NobodyIsNamed,
    /// The marker named a live command and was put back for it.
    ACommandIsNamed,
    /// The marker went between this command's look and its own move of it.
    ItWentAlready,
}

/// What:
///  Moves a marker away and asks,
///  of the file this command now holds alone,
///  whether it names a live command.
/// Why:
///   Asking about the path and then removing the path are two steps:
///  another command may have published its own whole marker between them,
///  and removing that one takes the right to start from a live command.
///  Renaming the marker away is the one step that says which file this command is asking about,
///  and a marker that turns out to name a live command is put back where it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rename(path, grave) ?? return 'it went already'; if (alive(grave)) { link(grave, path); return 'a live command names it' } rm(grave); return 'nobody'
/// ```
fn take_away_a_marker_that_names_nobody(path: &Path) -> Taken {
    let grave: PathBuf = a_private_name_beside(path);
    if std::fs::rename(path, &grave).is_err() {
        return Taken::ItWentAlready;
    }
    if holder_is_alive(&grave) {
        // What: The marker this command moved names a live command, so it goes back where it was.
        // Why:  A publication that lands between the move and this restore means the path holds another command's whole marker
        //       by then, and that one names its own live owner: the moved marker is then dropped rather than taking its place.
        let _restored: std::io::Result<()> = std::fs::hard_link(&grave, path);
        let _removed: std::io::Result<()> = std::fs::remove_file(&grave);
        return Taken::ACommandIsNamed;
    }
    let _removed: std::io::Result<()> = std::fs::remove_file(&grave);
    return Taken::NobodyIsNamed;
}

impl StarterMarker {
    /// What:
    ///  Takes the marker,
    ///  or nothing when another live command holds it.
    /// Why:
    ///   Three rounds are enough for the takeover:
    ///  each one either publishes this command's marker or takes away a dead command's,
    ///  and a live one ends the attempt.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// take(path) // { path } | undefined
    /// ```
    pub(super) fn take(path: &Path) -> std::io::Result<Option<Self>> {
        return Self::take_seamed(path, &mut do_nothing);
    }

    /// `take` with a call where a control may let a second command act between one marker's making and its publication.
    pub(super) fn take_seamed(
        path: &Path,
        before_the_publish: &mut dyn FnMut(),
    ) -> std::io::Result<Option<Self>> {
        // A platform that cannot name a process's birth cannot hold a marker another command may trust.
        let Ok(identity) = current_birth_identity() else {
            return Err(std::io::Error::other(
                "this platform cannot name a process's birth, so no starter marker can be trusted",
            ));
        };
        let content: String = format!("{} {identity}\n", std::process::id());
        for _round in 0..3 {
            match publish_a_whole_marker(path, content.as_str(), before_the_publish) {
                Ok(()) => {
                    return Ok(Some(Self {
                        path: path.to_path_buf(),
                        content,
                    }));
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                // A folder that is not there, or one this account may not write, is a start that cannot happen, never another
                // command's start.
                Err(refused) => return Err(refused),
            }
            match take_away_a_marker_that_names_nobody(path) {
                Taken::NobodyIsNamed | Taken::ItWentAlready => {}
                Taken::ACommandIsNamed => return Ok(None),
            }
        }
        return Ok(None);
    }
}

impl Drop for StarterMarker {
    fn drop(&mut self) {
        // What: The marker goes only while it still holds this command's own text.
        // Why:  Removed by its path alone, a finishing start removed the marker another command had published by then, and a
        //       third command then took that empty place: two starts beside one worktree.
        if matches!(read_plain_text(self.path.as_path()), Ok(current) if current == self.content) {
            let _removed: std::io::Result<()> = std::fs::remove_file(&self.path);
        }
    }
}

/// The call `take` makes between a marker's making and its publication:
/// none.
fn do_nothing() {}

/// What:
///  Whether the marker's owner is still a process with that birth identity.
/// Why:
///  A marker that cannot be read or parsed names nobody,
///  so it is nobody's and the next start takes it;
///  a marker that is a named pipe is no marker either,
///  and the read answers at once rather than waiting for a writer.
pub(super) fn holder_is_alive(path: &Path) -> bool {
    let Some(text) = read_plain_text(path).ok() else {
        return false;
    };
    let Some((number, identity)) = text.trim_end().split_once(' ') else {
        return false;
    };
    let Ok(pid) = number.parse::<i64>() else {
        return false;
    };
    return matches!(process_birth_identity(pid), Ok(Some(held)) if held == identity);
}
