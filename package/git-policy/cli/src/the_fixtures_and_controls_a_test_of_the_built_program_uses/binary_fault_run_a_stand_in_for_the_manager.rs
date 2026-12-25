//! What:
//!  The stand-ins for the user manager a control's fixture has none of:
//!  a thread that starts again any service of the fixture that ends,
//!  as production does at the next connection to the manager's socket,
//!  a program that stands where that manager's own client would,
//!  so the service a command starts runs under a tracer,
//!  and a flag that ends that thread however the control ends.
//! Why:
//!  A fault control kills or stops a service on purpose,
//!  and a wrapper command that then asks for one must find a manager that starts it again;
//!  a fault control whose fault must reach the process that writes its commit arms it on the start the command makes,
//!  and the wrapper makes that start through its manager where the session has one.
//!  The stand-ins are their own job,
//!  so they live in a file of their own and keep the run file inside the per-file line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! withManager(fixture, () => { /* a control whose services may end */ });
//! withTheFixturesManager(commit, runtime); // the manager's program is the fixture's own
//! ```

use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use crate::support_fixture_service::Fixture;
use crate::support_fixture_service_start::restart_ended_services;
use std::ffi::{
    OsStr,
    OsString,
};
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
use std::time::Duration;

/// Sets a flag when dropped,
/// so a thread that polls it ends however its owner ends.
struct EndsOnDrop<'flag>(&'flag AtomicBool);

impl Drop for EndsOnDrop<'_> {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

/// How often the stand-in for the user manager looks for an ended service.
const MANAGER_POLL: Duration = Duration::from_millis(5);

/// Runs `body` while a stand-in for the user manager starts again any service of the fixture that ends,
/// as production does at the next connection to the manager's socket.
pub(super) fn with_manager<T>(
    fixture: &Fixture,
    body: impl FnOnce() -> T,
) -> T {
    let finished: AtomicBool = AtomicBool::new(false);
    return std::thread::scope(|scope| {
        scope.spawn(|| {
            while !finished.load(Ordering::SeqCst) {
                restart_ended_services(fixture);
                std::thread::sleep(MANAGER_POLL);
            }
        });
        let _ends = EndsOnDrop(&finished);
        return body();
    });
}

/// What:
///  Writes the fixture's own `systemd-run`,
///  which stands where this session's manager's own client would:
///  the probe the wrapper asks first starts nothing and answers at once,
///  and the start the wrapper asks for runs `words` in front of the service.
/// Why:
///  The wrapper asks a manager only where the runtime directory and the bus address name one session
///  (`server_start_through_the_service_manager.rs` of the program library,
///  `manager_of_this_session`),
///  and this program is what it finds first on the fixture's `PATH`.
///  `words` is the tracer and its own words,
///  so the service the command starts is the traced one,
///  which is the process that writes its commit.
///  The stand-in is written here and says so where it is defined;
///  no bus is spoken,
///  because the address the fixture names holds a file nothing listens at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeStandIn(join(fixture.root, 'bin/systemd-run'), `#!/bin/sh\n...\nexec ${words} -- "$@"\n`);
/// ```
pub(super) fn a_manager_that_traces_the_service_it_starts(
    fixture: &Fixture,
    words: &[OsString],
) {
    let program: PathBuf = fixture.root.join("bin/systemd-run");
    let mut spelled: Vec<String> = Vec::with_capacity(words.len());
    for word in words {
        spelled.push(shell_quoted(word.as_os_str()));
    }
    let script: String = format!(
        "#!/bin/sh\n\
         # The stand-in for this session's user manager, written by the control's own fixture.\n\
         # Past the `--` stand the words a manager's client runs as its scope's own child.\n\
         while [ \"$#\" -gt 0 ] && [ \"$1\" != \"--\" ]; do shift; done\n\
         [ \"$#\" -gt 0 ] && shift\n\
         # The probe the wrapper asks first names /bin/true and nothing else: it starts no service, so nothing is traced.\n\
         if [ \"$#\" -eq 1 ] && [ \"$1\" = /bin/true ]; then exit 0; fi\n\
         exec {tracer} -- \"$@\"\n",
        tracer = spelled.join(" ")
    );
    executable(program.as_path(), script.as_bytes());
}

/// What:
///  Gives `command` the manager the fixture's `bin` holds:
///  a session whose bus lies inside the runtime directory `runtime`,
///  and nothing listening at it.
/// Why:
///  The wrapper takes a bus address inside the runtime directory it uses as proof that the manager is this
///  session's own (`bus_is_ours`),
///  so this one line is the whole of what makes the stand-in that manager;
///  the stand-in never speaks the protocol,
///  so no bus of this machine is reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// command.env('DBUS_SESSION_BUS_ADDRESS', `unix:path=${join(runtime, 'bus')}`);
/// ```
pub(super) fn with_the_fixtures_manager(
    command: &mut Command,
    runtime: &Path,
) {
    command.env(
        "DBUS_SESSION_BUS_ADDRESS",
        format!("unix:path={}", runtime.join("bus").display()),
    );
}

/// What:
///  `word` as the shell reads it back:
///  in single quotes,
///  with a quote of its own closed and reopened.
/// Why:
///  The tracer's words reach the stand-in through a program this file writes,
///  so a path holding a space or a quote must still arrive as one word to the `exec` (`AGENTS.md` rule `SYB`).
fn shell_quoted(word: &OsStr) -> String {
    let text: &str = word
        .to_str()
        .expect("a tracer word is text, so the stand-in's script can carry it");
    return format!("'{}'", text.replace('\'', r"'\''"));
}
