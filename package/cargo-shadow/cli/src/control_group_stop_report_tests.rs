//! What:
//! What the stop of a scope reports in the cases issue 6528 could not tell apart:
//! a member that has exited and only waits to be reaped,
//! a member that is still alive when the stop's bound passes,
//! a member that stands in a group below the scope,
//! a listing that could not be read,
//! a scope whose directory was gone,
//! and a listing that was cut at its own bound.
//! Why:
//! The install step refused a command after printing that a process cargo started "could not be stopped",
//! and the round that met it read the process from `ps` as a zombie (issue 6528).
//! A zombie holds no descriptor and can write nothing,
//! so the stop must count it as stopped;
//! a member that is really alive past the bound must be named,
//! with the time the stop waited and the state of what it was waiting for,
//! and the run must be treated as one that cannot be settled (the README's
//! "install and update then stop with the lockfiles neither rolled back nor accepted and the journal kept").
//! The kernel's `populated` word counts the groups below the scope,
//! so a scope whose own `cgroup.procs` is empty can still hold a live process
//! (`doc/troubleshooting/a-cgroup-does-not-count-a-member-that-has-exited.md`),
//! and the refusal must name that process rather than say nothing it listed can write.
//! Every control that runs a scope uses a delegated one and says so,
//! so none passes on a host that cannot give one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('what the stop reports', () => { it('a member that has exited is counted as stopped', ...) })
//! ```

/// Reads the fixture's ready file and the journal's records.
use std::fs;
/// Owns the path of the compiled fixture and of the ready file.
use std::path::{
    Path,
    PathBuf,
};
/// Starts the fixture and waits for it,
/// and holds a child that a control wants to leave as one that has exited and waits to be reaped.
use std::process::{
    Child,
    Command,
};
/// The bound of the contained run,
/// the time the stop is given to show the scope empty,
/// and how long reading its members may take.
use std::time::{
    Duration,
    Instant,
};

/// The bounded runner the fixture is started through,
/// and the error a run answers when its scope cannot be shown empty.
use crate::bounded_run::{
    Bound,
    QUIESCE_BOUND,
    RunError,
    output_within,
};
/// The proof that this host can give the tests a delegated scope,
/// the reads of the scope a test looks at afterwards,
/// and how long a clean-up waits for a group to empty.
use crate::cgroup_test_support::{
    STATE_WAIT,
    assert_scope_record,
    delegated_route,
    scope_directory_of,
    this_test_needs_a_delegated_scope,
    wait_until,
    wait_up_to,
};
/// The route of this host,
/// whose `systemctl` field names the manager a scope's unit is stopped through.
use crate::control_group::Route;
/// The manager's answer to a request to stop a unit,
/// the bound that request is given,
/// and the package's own retirement of a unit.
use crate::control_group::retire::{
    RETIRE_BOUND,
    StopAnswer,
    retire_unit,
};
/// The short program runner that asks the manager a question under a bound.
use crate::control_group_route_child_runs::run_asking;
/// The report's own words,
/// and the listing it is built from.
use crate::control_group_stop::report::{
    Listing,
    MemberListing,
    MemberStanding,
    StopReport,
};
/// The lockfile snapshot a transaction is begun over.
use crate::crates::LockSnapshot;
/// The fence of a test build that makes a real member survive every signal the stop sends.
use crate::failpoints::{
    Point,
    arm,
};
/// The transaction that records the scope of a run in its journal.
use crate::journal::begin;
/// The journals a workspace holds.
use crate::journal_support::journal_dirs;
/// The short-lived scratch repository of one test.
use crate::test_scratch::scratch;

/// The crate root every case uses.
const CRATE_DIR: &str = "package/s/one";

/// What:
/// `ZOMBIE_SOURCE` is the C source of the fixture whose member has exited and is not reaped by its parent.
/// Why:
/// A shell reaps its background children,
/// so only a program that forks and never waits can leave a member that has exited and waits to be reaped
/// (measured 2026-11-27:
/// `sh -c 'sleep 0.2 & sleep 600'` reaped the `sleep`,
/// and a zombie of its parent's leaving is reaped by the manager).
/// The fixture's holder prints the member's process id only after `/proc` shows it as a zombie,
/// so the run's stop happens while the member really is a zombie.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ZOMBIE_SOURCE = `
///   // fork a child that exits at once, never await it, then report and sleep`
/// ```
const ZOMBIE_SOURCE: &str = r#"
/* What: includes the process calls (fork, _exit, usleep, sleep) and the file calls the ready file needs.
   Why: the fixture forks its member and its holder, and tells the test when the member is a zombie. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/types.h>
#include <unistd.h>

/* What: reads the state letter of a process from its stat file, or 0 when it cannot.
   Why: the holder must show the member as a zombie and not merely as started. */
static char state_of(pid_t process) {
  char path[64];
  char text[512];
  snprintf(path, sizeof path, "/proc/%d/stat", (int) process);
  FILE *stat = fopen(path, "r");
  if (stat == NULL) {
    return 0;
  }
  size_t count = fread(text, 1, sizeof text - 1, stat);
  fclose(stat);
  text[count] = 0;
  char *after = strrchr(text, ')');
  if (after == NULL || after[1] != ' ') {
    return 0;
  }
  return after[2];
}

/* What: forks the member that exits at once, waits until it is a zombie, writes its id and then lives until it is killed.
   Why: this is the member the issue saw: exited, not reaped by its parent, holding nothing. */
static void hold_an_exited_member(const char *ready_path) {
  pid_t member = fork();
  if (member == 0) {
    _exit(0);
  }
  while (state_of(member) != 'Z') {
    usleep(1000);
  }
  /* What: records the group this process is in, beside the member's id.
     Why: the test compares it with the scope the journal recorded, so the member that exited is shown to be in that scope. */
  char group_partial[1024];
  snprintf(group_partial, sizeof group_partial, "%s.group.part", ready_path);
  FILE *group_in = fopen("/proc/self/cgroup", "r");
  FILE *group_out = fopen(group_partial, "w");
  if (group_in != NULL && group_out != NULL) {
    char group_text[1024];
    size_t group_count = fread(group_text, 1, sizeof group_text - 1, group_in);
    fwrite(group_text, 1, group_count, group_out);
  }
  if (group_in != NULL) {
    fclose(group_in);
  }
  if (group_out != NULL) {
    fclose(group_out);
    char group_path[1024];
    snprintf(group_path, sizeof group_path, "%s.group", ready_path);
    rename(group_partial, group_path);
  }
  char partial[1024];
  snprintf(partial, sizeof partial, "%s.part", ready_path);
  FILE *out = fopen(partial, "w");
  if (out != NULL) {
    fprintf(out, "%d\n%d\n", (int) member, (int) getpid());
    fclose(out);
    rename(partial, ready_path);
  }
  for (;;) {
    sleep(600);
  }
}

/* What: starts the holder, waits until the holder has reported its exited member, and then ends.
   Why: the stop of a scope after a normal exit is the path the issue's refusal came from,
   and the program must not end before its scope holds the member that has exited. */
int main(int count, char **arguments) {
  (void) count;
  pid_t holder = fork();
  if (holder == 0) {
    freopen("/dev/null", "r", stdin);
    freopen("/dev/null", "w", stdout);
    freopen("/dev/null", "w", stderr);
    hold_an_exited_member(arguments[1]);
    _exit(0);
  }
  while (access(arguments[1], F_OK) != 0) {
    usleep(1000);
  }
  return 0;
}
"#;

/// What:
/// `NESTED_SOURCE` is the C source of the fixture whose only live member stands in a group below the scope.
/// Why:
/// The kernel's `populated` word counts a group below the scope,
/// so this fixture makes the case the refusal used to misword:
/// the scope's own `cgroup.procs` is empty and `populated` is 1
/// (measured 2026-11-27 in `doc/troubleshooting/a-cgroup-does-not-count-a-member-that-has-exited.md`).
/// The program forks a member that makes `nested` below the scope,
/// moves itself into it,
/// and only then reports itself;
/// the program ends,
/// so the member in `nested` is all that is left and the direct child was reaped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NESTED_SOURCE = `
///   // fork a member, mkdir <scope>/nested, move the member in, report it, then end`
/// ```
const NESTED_SOURCE: &str = r#"
/* What: includes the calls that read /proc, make a directory, fork and sleep.
   Why: the fixture reads its own scope, makes a group below it and moves a member into it. */
#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/types.h>
#include <unistd.h>

/* What: writes the path of this process's scope below /sys/fs/cgroup into `out`, or an empty text when it cannot.
   Why: a group below the scope is made by its path, and only the version 2 line of /proc/self/cgroup names it. */
static void scope_path(char *out, size_t size) {
  FILE *in = fopen("/proc/self/cgroup", "r");
  char line[1024];
  out[0] = 0;
  if (in == NULL) {
    return;
  }
  while (fgets(line, sizeof line, in) != NULL) {
    if (strncmp(line, "0::", 3) == 0) {
      int written = snprintf(out, size, "/sys/fs/cgroup%s", line + 3);
      if (written > 0 && (size_t) written < size) {
        char *end = strchr(out, '\n');
        if (end != NULL) {
          *end = 0;
        }
      }
      break;
    }
  }
  fclose(in);
}

/* What: moves this process into the group whose cgroup.procs is `procs`, by writing its own id there.
   Why: a process moves itself into a group below its own when the group is delegated to its user, which is what makes the
   scope's own list empty while the kernel still counts a member. */
static int move_self_into(const char *procs) {
  FILE *out = fopen(procs, "w");
  if (out == NULL) {
    return -1;
  }
  int written = fprintf(out, "%d\n", (int) getpid());
  fclose(out);
  return written > 0 ? 0 : -1;
}

/* What: makes `nested` below the scope, moves into it and reports itself there, then lives until it is killed.
   Why: this is the member a refusal must name as one that stands below the scope and can still write. */
static void stand_below_the_scope(const char *ready_path) {
  char scope[1024];
  scope_path(scope, sizeof scope);
  if (scope[0] == 0) {
    _exit(2);
  }
  char nested[1200];
  snprintf(nested, sizeof nested, "%s/nested", scope);
  if (mkdir(nested, 0755) != 0 && errno != EEXIST) {
    _exit(3);
  }
  char procs[1300];
  snprintf(procs, sizeof procs, "%s/cgroup.procs", nested);
  if (move_self_into(procs) != 0) {
    _exit(4);
  }
  char partial[1200];
  snprintf(partial, sizeof partial, "%s.part", ready_path);
  FILE *out = fopen(partial, "w");
  if (out != NULL) {
    fprintf(out, "%d\n%s\n", (int) getpid(), nested);
    fclose(out);
    rename(partial, ready_path);
  }
  for (;;) {
    sleep(600);
  }
}

/* What: starts the member below the scope, waits until it has reported itself, and then ends.
   Why: the program must end so the run's stop begins, and the member it left is the only live one.
   The member's parent is this program, so it is re-parented when this program ends and keeps running. */
int main(int count, char **arguments) {
  (void) count;
  pid_t member = fork();
  if (member == 0) {
    freopen("/dev/null", "r", stdin);
    freopen("/dev/null", "w", stdout);
    freopen("/dev/null", "w", stderr);
    stand_below_the_scope(arguments[1]);
    _exit(0);
  }
  while (access(arguments[1], F_OK) != 0) {
    usleep(1000);
  }
  return 0;
}
"#;

/// What:
/// `fn compile_fixture(directory: &Path, name: &str, source: &str) -> PathBuf` builds one fixture in `directory` and answers
/// its path.
/// Why:
/// Each fixture is a program of the test that needs it,
/// so two tests never share one binary,
/// and its schedule is made before the run that is judged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compileFixture(directory: string, name: string, source: string): string
/// ```
fn compile_fixture(
    directory: &Path,
    name: &str,
    source: &str,
) -> PathBuf {
    let source_path: PathBuf = directory.join(format!("{name}.c"));
    let program: PathBuf = directory.join(name);
    fs::write(&source_path, source).expect("write the C source");
    let status = Command::new("cc")
        .arg("-o")
        .arg(&program)
        .arg(&source_path)
        .status()
        .expect(
            "a C compiler named cc must be on PATH: the controls of a report compile small C fixtures",
        );
    assert!(status.success(), "the C fixture did not compile");
    return program;
}

/// A disposable repository whose crate root holds a lockfile.
fn repository() -> tempfile::TempDir {
    let root = scratch();
    fs::create_dir_all(root.path().join(CRATE_DIR)).expect("dir");
    fs::write(root.path().join(CRATE_DIR).join("Cargo.lock"), "original").expect("lock");
    return root;
}

/// The snapshot of the lockfile of a case.
fn snapshot() -> LockSnapshot {
    return LockSnapshot {
        crate_dir: CRATE_DIR.to_string(),
        source: "original".to_string(),
    };
}

/// A bound for the contained run of these tests.
fn bound(limit: Duration) -> Bound {
    return Bound {
        limit,
        what: "the contained command".to_string(),
        rerun: "contained-command".to_string(),
    };
}

/// What:
/// `fn unit_of(scope: &Path) -> String` is the name of the unit a scope's directory belongs to.
/// Why:
/// The manager names a scope by its unit,
/// and a test holds only the scope's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unitOf(scope: string): string   // basename(scope)
/// ```
fn unit_of(scope: &Path) -> String {
    return scope
        .file_name()
        .map(|name| return name.to_string_lossy().into_owned())
        .unwrap_or_default();
}

/// What:
/// `fn retire(scope: &Path, systemctl: &str) -> Result<StopAnswer, String>` asks the manager to stop the scope
/// unit a test's run made,
/// through the package's own retirement,
/// and answers what the manager said.
/// Why:
/// A stop a manager refused is the one state in which the scope's directory stays,
/// so the answer is kept and named by the wait that follows,
/// and no unit of this test stays loaded once its members are gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function retire(scope: string, systemctl: string): 'stopped' | 'already-not-loaded'   // throws the reason
/// ```
fn retire(
    scope: &Path,
    systemctl: &str,
) -> Result<StopAnswer, String> {
    return retire_unit(systemctl, &unit_of(scope), RETIRE_BOUND);
}

/// Stops a scope a test left behind,
/// through its recorded path,
/// and waits until it is empty or gone.
fn clean_up(scope: &Path) {
    let _ = fs::write(scope.join("cgroup.kill"), "1");
    wait_until("the scope's end", &|| {
        return !scope.exists()
            || fs::read_to_string(scope.join("cgroup.events")).is_ok_and(|text| {
                return text.contains("populated 0");
            });
    });
    let route: Route = delegated_route();
    let _ = retire(scope, &route.systemctl);
}

/// What:
/// `fn empty_the_nested_group(scope: &Path, nested: &Path, bound: Duration)` writes `cgroup.kill` on the scope,
/// waits up to `bound` for the group below it to list no process,
/// and fails with what that write answered and the state of every process the group still lists.
/// Why:
/// The write is the one step of the clean-up that can fail without a word,
/// and a member still listed after it is told from one the kill never reached by its own state:
/// a member that has exited or gone was slow to leave,
/// and one alive in any other state is a kill that did not take it (issue 6650).
/// The failure used to say only that the group's end did not happen in time,
/// which told the two apart for nobody.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function emptyTheNestedGroup(scope: string, nested: string, bound: number): void  // throws with the write's answer and each member
/// ```
fn empty_the_nested_group(
    scope: &Path,
    nested: &Path,
    bound: Duration,
) {
    // What:     `killed` is what the kernel answered the write that kills the scope's members.
    // Why:      A write the kernel refused and a write it took leave the same group behind, and only this record
    //           tells them apart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let killed: Error | undefined
    // try { writeFileSync(path.join(scope, 'cgroup.kill'), '1') } catch (error) { killed = error }
    // ```
    let killed: std::io::Result<()> = fs::write(scope.join("cgroup.kill"), "1");
    // What:     `emptied` says whether the group listed no process before the bound passed.
    // Why:      A wait that answers instead of asserting is what lets the failure be built from what is still there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const emptied = waitUpTo(bound, () => readFileSync(path.join(nested, 'cgroup.procs'), 'utf8').trim() === '')
    // ```
    // What:     `wait_up_to(bound, ...)` waits for the group below the scope to list no process.
    // Why:      A group the kernel has already taken away lists nothing either, and that is the state this wait must
    //           read as empty: `ENOENT` is a name that is gone with the group, and `ENODEV` is what a read of a removed
    //           group's file answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const emptied = waitUpTo(bound, () => {
    //   try { return readFileSync(path.join(nested, 'cgroup.procs'), 'utf8').trim() === '' }
    //   catch (error) { if (error.code === 'ENOENT' || error.code === 'ENODEV') return true; throw error }
    // })
    // ```
    let emptied: bool = wait_up_to(bound, &|| {
        return match fs::read_to_string(nested.join("cgroup.procs")) {
            Ok(text) => text.trim().is_empty(),
            // A group the kernel removed lists no process: `ENODEV` is the answer of a removed group's own file,
            // and `ENOENT` says the directory itself is gone (the race the group's removal runs, recorded in `doc/troubleshooting/`).
            Err(error) => {
                error.raw_os_error() == Some(rustix::io::Errno::NODEV.raw_os_error())
                    || error.kind() == std::io::ErrorKind::NotFound
            }
        };
    });
    assert!(
        emptied,
        "{}",
        a_nested_group_that_did_not_empty(scope, nested, bound, &killed)
    );
}

/// What:
/// `fn what_a_group_says(group: &Path) -> String` is a group's own two records as text:
/// the kernel's `populated` and `frozen` words in its `cgroup.events`,
/// and the process ids its `cgroup.procs` lists,
/// each as the file answered it or as the error that kept it from being read.
/// Why:
/// A group a clean-up is still waiting on is a group whose own files are the state a reader needs,
/// and a read that failed is a fact about the group as well:
/// a removed group's file answers `ENODEV` and a directory that is gone answers `ENOENT`,
/// which is the race issue 6650 met.
/// The ids alone would not say whether the kernel still counts a group as populated,
/// and the words alone would not say whether a process is listed in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatAGroupSays(group: string): string
/// ```
fn what_a_group_says(group: &Path) -> String {
    // What:     `events` is the kernel's own record of the group, quoted so its two lines stay one field of the
    //           message.
    // Why:      The `populated` word is what tells a group the kernel still counts from one it has freed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const events = quote(readOrError(path.join(group, 'cgroup.events')))
    // ```
    let events: String = match fs::read_to_string(group.join("cgroup.events")) {
        Ok(text) => format!("{text:?}"),
        Err(error) => format!("unreadable ({error})"),
    };
    // What:     `listed` is the process ids the group lists, quoted for the same reason.
    // Why:      A group whose events still count something and whose list is empty is not the same state as one that
    //           lists a member, and the message has to be able to show either.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listed = quote(readOrError(path.join(group, 'cgroup.procs')))
    // ```
    let listed: String = match fs::read_to_string(group.join("cgroup.procs")) {
        Ok(text) => format!("{text:?}"),
        Err(error) => format!("unreadable ({error})"),
    };
    return format!("cgroup.events: {events}, cgroup.procs: {listed}");
}

/// What:
/// `fn a_nested_group_that_did_not_empty(scope: &Path, nested: &Path, bound: Duration, killed: &std::io::Result<()>) -> String` is
/// the sentence a clean-up fails with when the group below the scope still lists a process at its bound:
/// what the `cgroup.kill` write answered,
/// every process the group lists with its state,
/// and the group's own `cgroup.events` and `cgroup.procs`,
/// and how to read the two cases apart.
/// Why:
/// The control of issue 6650 failed at its twenty-second bound in four of the ten whole-suite runs on record,
/// and its message named neither the write's answer nor the members left,
/// so a reader could not tell a kill that never arrived from a member that was slow to leave
/// (a same-vendor second read of `0.1.5-alpha.18`,
/// 2026-11-28).
/// The group's own records were added last:
/// they are the state a reader of a failed clean-up reads the two cases out of,
/// and a failure that only listed processes could not show a group the kernel had already freed
/// (`doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md`,
/// "Low 6").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aNestedGroupThatDidNotEmpty(scope: string, nested: string, bound: number, killed: unknown): string
/// ```
fn a_nested_group_that_did_not_empty(
    scope: &Path,
    nested: &Path,
    bound: Duration,
    killed: &std::io::Result<()>,
) -> String {
    // What:     `written` says whether the kernel took the kill or refused it, with the refusal's own words.
    // Why:      A refused write is the first case a reader has to be able to rule out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const written = killed === undefined ? 'the kernel took it' : `it was refused (${killed})`
    // ```
    let written: String = match killed {
        Ok(()) => format!(
            "the kernel took the write of {}/cgroup.kill",
            scope.display()
        ),
        Err(error) => format!(
            "the write of {}/cgroup.kill was refused ({error})",
            scope.display()
        ),
    };
    // What:     `listed` is every process the group below the scope still lists, each with its state, or the words
    //           that say why none could be read.
    // Why:      The state is the whole difference between a member that was leaving and one the kill never reached.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listed = whatAGroupStillLists(nested)
    // ```
    let listed: String = what_a_group_still_lists(nested);
    // What:     `records` is the group's own two files as they answered this look.
    // Why:      A member list that has not caught up and a group the kernel has freed are told apart by these two
    //           reads and by nothing in the process states.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const records = whatAGroupSays(nested)
    // ```
    let records: String = what_a_group_says(nested);
    return format!(
        "the nested group {} still listed a process at the bound of {bound:?}: {written}, every process it lists: {listed}, and its own records: {records}. A member that has exited or is no longer there was slow to leave; one alive in any other state is a member the kill did not take",
        nested.display()
    );
}

/// What:
/// `fn what_a_group_still_lists(group: &Path) -> String` reads a group's `cgroup.procs` and names every process it
/// lists with the state of that process.
/// Why:
/// A count would not say whether the members were leaving or were never killed,
/// and the ids alone would send a reader to `/proc` by hand while the state is one read away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatAGroupStillLists(group: string): string
/// ```
fn what_a_group_still_lists(group: &Path) -> String {
    // What:     `listed` is the group's cgroup.procs as text, one process id per line.
    // Why:      That file is the kernel's own list of the processes the group holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let listed: string
    // try { listed = readFileSync(path.join(group, 'cgroup.procs'), 'utf8') } catch (error) { return `nothing could be read (${error})` }
    // ```
    let listed: String = match fs::read_to_string(group.join("cgroup.procs")) {
        Ok(text) => text,
        Err(error) => {
            return format!("nothing, because its cgroup.procs could not be read ({error})");
        }
    };
    // Every process the message names, one entry each.
    let mut named: Vec<String> = Vec::new();
    for pid in listed.split_whitespace() {
        named.push(what_a_process_shows(pid));
    }
    if named.is_empty() {
        return "no process at all, so the bound passed on a group that was already empty"
            .to_string();
    }
    return named.join("; ");
}

/// What:
/// `fn what_a_process_shows(pid: &str) -> String` is one process the group listed,
/// read from `/proc/<pid>/stat`:
/// whether it is alive,
/// has exited and waits to be reaped,
/// or is no longer there at all.
/// Why:
/// Those three are what tell a kill that never arrived from a member that was slow to leave,
/// and the state letter of the stat file is the kernel's own word for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatAProcessShows(pid: string): string
/// ```
fn what_a_process_shows(pid: &str) -> String {
    // What:     `stat` is that process's stat file, whose second field is its command name in brackets and whose
    //           third is its state letter.
    // Why:      A read that fails is the kernel saying no process has that id any more, which is the slow-to-leave
    //           case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let stat: string
    // try { stat = readFileSync(`/proc/${pid}/stat`, 'utf8') } catch (error) { return `${pid} is no longer there (${error})` }
    // ```
    let stat: String = match fs::read_to_string(format!("/proc/{pid}/stat")) {
        Ok(text) => text.trim().to_string(),
        Err(error) => {
            return format!(
                "{pid} has no process any more (/proc/{pid}/stat could not be read: {error}), so the group's listing has not caught up with a member that left"
            );
        }
    };
    // What:     `after_name` is that file from its closing bracket on, whose first word is the state letter.
    // Why:      A command name may hold a bracket and spaces (`(a) b`), so the split is taken at the last closing
    //           bracket.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const afterName = stat.slice(stat.lastIndexOf(')') + 1)
    // ```
    let after_name: &str = match stat.rsplit_once(')') {
        Some((_, rest)) => rest,
        None => {
            return format!("{pid} is listed and its stat file has no command name: {stat:?}");
        }
    };
    // What:     `state` is the letter the kernel gives that process: `R` running, `S` sleeping, `D` in an uninterruptible
    //           sleep, `T` stopped, `Z` exited and waiting to be reaped, `I` idle.
    // Why:      The message reads the state, so the letter is the fact it is built from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = afterName.trim().split(/\s+/)[0]
    // ```
    let state: &str = after_name.split_whitespace().next().unwrap_or("");
    // What:     `reading` is what that letter means for a reader of the failure.
    // Why:      A zombie can write nothing and is only waiting for its parent, where any other state is a process
    //           still able to write.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reading = state === 'Z' ? 'has exited and waits to be reaped, so it can write nothing' : 'is alive, so the kill did not take it'
    // ```
    let reading: &str = match state {
        "Z" => "has exited and waits to be reaped, so it can write nothing",
        "X" => "is dead",
        "R" | "S" | "D" | "I" | "T" | "t" => "is alive, so the kill did not take it",
        _ => "is in a state this test does not know",
    };
    return format!("{pid} {reading} (state {state:?} of /proc/{pid}/stat: {stat})");
}

/// How long each step of `clean_up_a_nested_scope` is given before the step is a failure.
/// Why:
/// Measured on this host as found on 2026-12-10,
/// eight runs of
/// `control_group_stop::report_tests::a_member_in_a_group_below_the_scope_is_named_where_it_stands_and_as_one_that_may_still_write`,
/// split by the step each run waited on:
/// `empty_the_nested_group` took 0.015 ms to 0.039 ms,
/// the removal of the group below the scope 0.024 ms to 0.038 ms,
/// the retirement of the scope's unit,
/// which is the host's route discovery and the manager's own question together,
/// 101.8 ms to 132.6 ms,
/// the wait for the scope's directory to go 0.005 ms to 0.024 ms,
/// and the whole test 307 ms to 356 ms
/// (the raw rows of both arms are in `doc/what-a-nested-scopes-clean-up-waits-on-measured-2026-12-10.tsv`;
/// the manager's question alone took 50.8 ms to 56.1 ms in the arm that resolved the route once before that step,
/// and its whole test took 307 ms to 337 ms in ten runs there).
/// The slowest step measured is the retirement,
/// so this bound is at least 150 times it,
/// and no healthy run reaches it:
/// the group below the scope was empty at the first look in 8 of 8 runs,
/// because the write of `cgroup.kill` had already taken its member by the time the wait began.
/// A kernel event cannot replace these waits:
/// a group the kernel takes away wakes no `poll` on its `cgroup.events`,
/// which is the state issue 6650 met,
/// so an event wait alone would sit out its whole bound on exactly the case that used to fail
/// (probed 2026-12-10,
/// in `doc/what-a-nested-scopes-clean-up-waits-on-measured-2026-12-10.md`:
/// the poll returned only at its own three-second timeout,
/// and the read of the removed group's `cgroup.events` answered `ENODEV`).
/// The number itself is the one every wait for a state in these tests uses (`STATE_WAIT`),
/// not a second patience typed here.
const CLEAN_UP_STEP: Duration = STATE_WAIT;

/// What:
/// `fn remove_a_nested_group(nested: &Path, bound: Duration)` removes the group a test made below the scope,
/// and fails with the last removal's refusal and the group's own records.
/// Why:
/// The kernel removes a cgroup's directory only once it has freed the group,
/// so a removal that is still refused is a group the kernel still holds,
/// and the removal's own answer is the fact a reader needs.
/// Retrying is the whole wait:
/// the removal was taken at its first attempt in 8 of 8 measured runs (0.024 ms to 0.038 ms),
/// so the bound only ends a group the kernel never frees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeANestedGroup(nested: string, boundMs: number): void   // throws the last refusal and the group's state
/// ```
fn remove_a_nested_group(
    nested: &Path,
    bound: Duration,
) {
    // What:     `refusal` is the last answer the removal gave, kept so the failure can quote it.
    // Why:      Every attempt of the wait may be refused for the same reason, and the failure that names only the
    //           bound would send a reader to `strace` for a refusal one word long.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let refusal: unknown
    // ```
    let refusal: std::cell::Cell<Option<std::io::Error>> = std::cell::Cell::new(None);
    // What:     `removed` says whether the group's directory went before the bound passed.
    // Why:      A group that is not there is removed, whoever removed it, so that answer is taken as the removal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removed = waitUpTo(bound, () => { try { rmdirSync(nested); return true } catch (error) { refusal = error; return false } })
    // ```
    let removed: bool = wait_up_to(bound, &|| {
        if !nested.exists() {
            return true;
        }
        return match fs::remove_dir(nested) {
            Ok(()) => true,
            Err(error) => {
                refusal.set(Some(error));
                false
            }
        };
    });
    assert!(
        removed,
        "{}",
        a_nested_group_that_could_not_be_removed(nested, bound, &refusal)
    );
}

/// What:
/// `fn a_nested_group_that_could_not_be_removed(nested: &Path, bound: Duration, refusal: &std::cell::Cell<Option<std::io::Error>>) -> String` is
/// the sentence a clean-up fails with when the group below the scope is still there at its bound.
/// Why:
/// The wait for the removal used to fail with the group's path and nothing else,
/// which said neither why the removal was refused nor what the kernel counted in the group,
/// so a reader had to reproduce the run to learn either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aNestedGroupThatCouldNotBeRemoved(nested: string, bound: number, refusal: unknown): string
/// ```
fn a_nested_group_that_could_not_be_removed(
    nested: &Path,
    bound: Duration,
    refusal: &std::cell::Cell<Option<std::io::Error>>,
) -> String {
    // What:     `answered` is the last removal's refusal, or the word that the wait saw the group gone and still
    //           did not end.
    // Why:      The refusal is the first fact a reader needs, and the group's records are the second.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answered = refusal ?? 'no removal was attempted'
    // ```
    let answered: String = match refusal.take() {
        Some(error) => format!("the last attempt was refused ({error})"),
        None => {
            "no attempt was refused, and the group's directory was there at the bound".to_string()
        }
    };
    // What:     `records` is the group's own two files as this look read them.
    // Why:      A group whose `cgroup.events` still counts something in it is one the kernel has not freed, which is
    //           the state that makes a removal wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const records = whatAGroupSays(nested)
    // ```
    let records: String = what_a_group_says(nested);
    return format!(
        "the nested group {} could not be removed at the bound of {bound:?}: {answered}, and its own records: {records}. The kernel removes a cgroup's directory once it has freed the group, so a group whose records still count something in it is one the kernel has not freed",
        nested.display()
    );
}

/// What:
/// `fn wait_for_the_scope_to_be_gone(scope: &Path, systemctl: &str, retired: &Result<StopAnswer, String>, bound:
/// Duration)` waits
/// for the scope's own directory to go,
/// and fails with what the manager answered the stop and what the unit and the group say now.
/// Why:
/// The manager removes a scope's directory when its stop job ends the unit,
/// so a directory that stays is a unit the manager has not freed,
/// and the failure used to name the path and the bound alone.
/// The stop's own answer is the fact that tells a manager that refused the stop from one whose stop job is still
/// running.
/// The wait itself is measured at 0.005 ms to 0.024 ms in 8 of 8 runs after the stop question returned,
/// so it is a guard and never a wait a healthy run spends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForTheScopeToBeGone(scope: string, systemctl: string, retired: unknown, boundMs: number): void
/// ```
fn wait_for_the_scope_to_be_gone(
    scope: &Path,
    systemctl: &str,
    retired: &Result<StopAnswer, String>,
    bound: Duration,
) {
    // What:     `gone` says whether the directory went before the bound passed.
    // Why:      The directory is the one thing whose absence says the manager freed the scope.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gone = waitUpTo(bound, () => !existsSync(scope))
    // ```
    let gone: bool = wait_up_to(bound, &|| {
        return !scope.exists();
    });
    assert!(
        gone,
        "{}",
        a_scope_that_did_not_go(scope, systemctl, retired, bound)
    );
}

/// What:
/// `fn a_scope_that_did_not_go(scope: &Path, systemctl: &str, retired: &Result<StopAnswer, String>, bound: Duration) -> String` is
/// the sentence a clean-up fails with when the scope's directory is still there at its bound.
/// Why:
/// A scope's directory that stays is either a unit the manager still loads,
/// a stop job it has not finished,
/// or a group the kernel has not freed,
/// and the three are told apart by the manager's own words about the unit and the group's own records.
/// A failure that named only the path left a reader to ask the manager by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aScopeThatDidNotGo(scope: string, systemctl: string, retired: unknown, boundMs: number): string
/// ```
fn a_scope_that_did_not_go(
    scope: &Path,
    systemctl: &str,
    retired: &Result<StopAnswer, String>,
    bound: Duration,
) -> String {
    // What:     `unit` is the name the manager knows the scope by.
    // Why:      Every question the sentence reports is asked of that unit, so a reader can copy it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unit = unitOf(scope)
    // ```
    let unit: String = unit_of(scope);
    // What:     `answered` is what the manager said when it was asked to stop the unit.
    // Why:      A refusal is the first case a reader has to be able to rule out, and its own words rule it out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answered = retired.ok ? retired.value : `the question failed (${retired.error})`
    // ```
    let answered: String = match retired {
        Ok(StopAnswer::Stopped) => "it carried the stop out".to_string(),
        Ok(StopAnswer::AlreadyNotLoaded) => {
            "it did not load the unit, so the unit had already been collected".to_string()
        }
        Err(reason) => format!("the question could not be answered ({reason})"),
    };
    // What:     `reports` is the state the unit is in now, read from the manager.
    // Why:      The manager is the only thing that can say whether the unit is still loaded, so its own answer is
    //           quoted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reports = whatTheUnitReports(systemctl, unit)
    // ```
    let reports: String = what_the_unit_reports(systemctl, &unit);
    // What:     `records` is the directory's own two files as this look read them.
    // Why:      A group whose records still count something in it is one the kernel has not freed, which no question
    //           to the manager can show.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const records = whatAGroupSays(scope)
    // ```
    let records: String = what_a_group_says(scope);
    return format!(
        "the scope's directory {} was still there at the bound of {bound:?}: the manager was asked to stop the unit {unit} and {answered}, the unit reports {reports}, and the scope's own records: {records}. A directory that stays is a scope the manager has not freed, so the manager's state of the unit and the kernel's record of the group are the two facts that tell a scope still loaded from one whose group the kernel still counts",
        scope.display()
    );
}

/// What:
/// `fn what_the_unit_reports(systemctl: &str, unit: &str) -> String` asks the user manager what state a unit is in,
/// under the bound the stop question is given,
/// and answers its words or the reason the question could not be answered.
/// Why:
/// Only the manager knows whether a unit is still loaded and whether its stop job has run,
/// and a failure a reader cannot act on is worse than no failure at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatTheUnitReports(systemctl: string, unit: string): string
/// ```
fn what_the_unit_reports(
    systemctl: &str,
    unit: &str,
) -> String {
    // What:     `arguments` is the one question a reader would ask by hand: the unit's load state, its active state
    //           and its sub-state, which `systemctl show` prints one per line.
    // Why:      The flags are the machine's rules for every `systemctl` call: `--user` keeps it on this account's
    //           manager, and `--no-ask-password` never opens a password dialog on a desktop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arguments = ['--user', '--no-ask-password', 'show', '--property=LoadState', '--property=ActiveState', '--property=SubState', unit]
    // ```
    let arguments: [&str; 7] = [
        "--user",
        "--no-ask-password",
        "show",
        "--property=LoadState",
        "--property=ActiveState",
        "--property=SubState",
        unit,
    ];
    return match run_asking(systemctl, &arguments, &[], RETIRE_BOUND) {
        Ok(answered) => format!(
            "`systemctl --user show {unit}` (status {:?}): {}",
            answered.status.code(),
            String::from_utf8_lossy(&answered.out).trim()
        ),
        Err(reason) => {
            format!("`systemctl --user show {unit}` could not be answered ({reason})")
        }
    };
}

/// Stops a scope a test left behind whose `nested` group this test made,
/// removes that group,
/// stops the scope's unit,
/// and waits until the scope itself is gone.
/// Why the group is removed here:
/// the manager removes a scope's directory only when nothing is below it,
/// so a group this test made would keep the scope of the host behind;
/// and a scope whose directory the test removed first stays an active unit,
/// so the unit is stopped after the group is gone,
/// when there is nothing left for its own removal to fail on.
/// Why each step keeps its answer:
/// the three waits of this clean-up are guards,
/// not waits a healthy run spends
/// (measured 2026-12-10:
/// 0.015 ms to 132.6 ms for a step,
/// 307 ms to 356 ms for the whole test),
/// so a run that reaches a bound is a broken host state,
/// and every step's failure names what it waited on and the state it found.
fn clean_up_a_nested_scope(
    scope: &Path,
    nested: &Path,
) {
    empty_the_nested_group(scope, nested, CLEAN_UP_STEP);
    // The group is empty now, so the directory below the scope can be removed; a removal that is still refused is retried.
    remove_a_nested_group(nested, CLEAN_UP_STEP);
    // The manager removes a scope it could not remove while the group was below it only when it is asked to end the unit, so the
    // package's own retirement is asked last.
    let route: Route = delegated_route();
    let retired: Result<StopAnswer, String> = retire(scope, &route.systemctl);
    wait_for_the_scope_to_be_gone(scope, &route.systemctl, &retired, CLEAN_UP_STEP);
}

/// The control issue 6528 asks for first:
/// a member that has exited and is not reaped by its parent is counted as stopped,
/// so the run shows quiescence,
/// its scope is recorded as settled,
/// and nothing is reported as a writer that may remain.
/// The fixture says the member was a zombie before the run's program ended,
/// so the stop met a member that had exited,
/// and the run's own answer is the subject.
#[test]
fn a_member_that_has_exited_and_waits_to_be_reaped_is_counted_as_stopped() {
    this_test_needs_a_delegated_scope();
    let directory = scratch();
    let program: PathBuf = compile_fixture(directory.path(), "zombie", ZOMBIE_SOURCE);
    let ready: PathBuf = directory.path().join("exited-member");
    let root = repository();
    let transaction = begin(root.path(), &[snapshot()], false).expect("begin");
    let journal: PathBuf = journal_dirs(root.path())
        .into_iter()
        .next()
        .expect("a journal");

    let result = output_within(
        Command::new(&program).arg(&ready),
        None,
        &bound(Duration::from_secs(60)),
    );

    let groups: String = journal.join("groups").display().to_string();
    assert_scope_record(&groups);
    let scope: PathBuf = scope_directory_of(&groups);
    let record: String = fs::read_to_string(&groups).expect("the record");
    let settled: bool = record.lines().any(|line| {
        return line.starts_with("settled ");
    });
    clean_up(&scope);
    assert!(
        ready.exists(),
        "the fixture never saw its member as a zombie, so the stop met no exited member"
    );
    let member: i32 = fs::read_to_string(&ready)
        .expect("the member's id")
        .lines()
        .next()
        .expect("a first line")
        .trim()
        .parse::<i32>()
        .expect("a process id");
    assert!(
        result.is_ok(),
        "a member that had exited and held nothing kept the run from showing quiescence: {result:?} \
         (member {member})"
    );
    assert!(
        !transaction.writers_may_remain(),
        "the scope reported writers that may remain although its member had exited"
    );
    assert!(
        settled,
        "the run did not record the end of its scope: {record:?}"
    );
    // The member that exited was in the very scope the journal recorded, and not merely in some group of this host.
    crate::cgroup_test_support::assert_ran_in_recorded_scope(
        &groups,
        &fs::read_to_string(directory.path().join("exited-member.group"))
            .expect("the holder's group"),
        &crate::cgroup_test_support::wrapper_group(),
    );
    drop(transaction);
}

/// The control issue 6528 asks for second,
/// at the stop's own level:
/// a member that is still alive when the stop's bound passes is named in the report,
/// with the time the stop waited and the state of what it was waiting for,
/// and the run is one whose writers may remain.
/// A test build makes the member survive every signal the stop sends
/// (`Point::ContainmentUnkillableMember`),
/// which is what a member in an uninterruptible wait does on a loaded host:
/// the stop really runs to its deadline and really finds the member there.
#[test]
fn a_member_alive_past_the_stop_bound_is_named_with_the_time_the_stop_waited() {
    this_test_needs_a_delegated_scope();
    let root = repository();
    let transaction = begin(root.path(), &[snapshot()], false).expect("begin");
    let journal: PathBuf = journal_dirs(root.path())
        .into_iter()
        .next()
        .expect("a journal");
    let ready: PathBuf = root.path().join("writer-ready");
    let script: String = format!(
        "setsid sh -c 'exec </dev/null >/dev/null 2>&1; : > {ready}; exec sleep 600' & while [ ! -e {ready} ]; do sleep 0.02; done; exit 0",
        ready = ready.display()
    );
    arm(Point::ContainmentUnkillableMember);
    let started: Instant = Instant::now();

    let result = output_within(
        Command::new("sh").args(["-c", &script]),
        None,
        &bound(Duration::from_secs(60)),
    );
    let elapsed: Duration = started.elapsed();

    let groups: String = journal.join("groups").display().to_string();
    assert_scope_record(&groups);
    let scope: PathBuf = scope_directory_of(&groups);
    let record: String = fs::read_to_string(&groups).expect("the record");
    clean_up(&scope);
    assert!(
        ready.exists(),
        "the member was not running before the stop, so the test shows nothing"
    );
    assert!(
        !crate::failpoints::fires(Point::ContainmentUnkillableMember),
        "the member survived no signal, so the stop never met it"
    );
    let error: RunError = result.expect_err("a member that is alive past the bound is not stopped");
    let said: String = error.to_string();
    assert!(
        matches!(error, RunError::NotQuiescent { .. }),
        "a member that outlives the bound was reported as another failure: {said}"
    );
    assert!(
        elapsed >= QUIESCE_BOUND,
        "the stop answered before its bound of {QUIESCE_BOUND:?}: {elapsed:?}"
    );
    assert!(
        said.contains("waited"),
        "the refusal does not say how long the stop waited: {said}"
    );
    assert!(
        said.contains("it is alive, so it can still write"),
        "the refusal does not name the live member with its state: {said}"
    );
    assert!(
        transaction.writers_may_remain(),
        "the scope was not told that writers may remain although a member outlived the bound"
    );
    assert!(
        !record.lines().any(|line| {
            return line.starts_with("settled ");
        }),
        "the run recorded the end of its scope although a member outlived the bound: {record:?}"
    );
    drop(transaction);
}

/// A live writer in the scope's own group,
/// started by a payload that ends once the writer is ready,
/// so the stop that follows is the one this test judges.
fn leave_a_writer(ready: &Path) -> String {
    return format!(
        "setsid sh -c 'exec </dev/null >/dev/null 2>&1; : > {ready}; exec sleep 600' & while [ ! -e {ready} ]; do sleep 0.02; done; exit 0",
        ready = ready.display()
    );
}

/// Issue 6528's review,
/// Medium 1:
/// the scope's own `cgroup.procs` is empty while the kernel still reports the scope populated,
/// because its only live member stands in a group below it.
/// The refusal must name that member as one that may still write,
/// and must say where it stands,
/// because `populated` counts the groups below the scope and the lockfiles hang on what can still write.
#[test]
fn a_member_in_a_group_below_the_scope_is_named_where_it_stands_and_as_one_that_may_still_write() {
    this_test_needs_a_delegated_scope();
    let directory = scratch();
    let program: PathBuf = compile_fixture(directory.path(), "nested", NESTED_SOURCE);
    let ready: PathBuf = directory.path().join("nested-member");
    let root = repository();
    let transaction = begin(root.path(), &[snapshot()], false).expect("begin");
    let journal: PathBuf = journal_dirs(root.path())
        .into_iter()
        .next()
        .expect("a journal");

    // The stop reports at once that a member could not be stopped, so the report is made while the member below the scope
    // really stands there (`report_now`), and nothing was killed that could have emptied the group first.
    arm(Point::ContainmentStopStuck);
    let result = output_within(
        Command::new(&program).arg(&ready),
        None,
        &bound(Duration::from_secs(60)),
    );

    let groups: String = journal.join("groups").display().to_string();
    assert_scope_record(&groups);
    let scope: PathBuf = scope_directory_of(&groups);
    let own: String = fs::read_to_string(scope.join("cgroup.procs")).unwrap_or_default();
    let nested: PathBuf = scope.join("nested");
    let readiness: String = fs::read_to_string(&ready).unwrap_or_default();
    let member: i32 = readiness
        .lines()
        .next()
        .unwrap_or_default()
        .trim()
        .parse::<i32>()
        .unwrap_or(0);
    let member_group: String =
        fs::read_to_string(format!("/proc/{member}/cgroup")).unwrap_or_default();
    let populated: String = fs::read_to_string(scope.join("cgroup.events")).unwrap_or_default();
    clean_up_a_nested_scope(&scope, &nested);

    // The case really is the one under test: the scope's own group is empty, the kernel still reports it populated, and the
    // member really stands in the group below the scope.
    assert!(
        member > 0 && readiness.lines().nth(1) == Some(nested.display().to_string().as_str()),
        "the fixture did not report a member below the scope, so the test shows nothing: {readiness:?}"
    );
    assert!(
        own.trim().is_empty(),
        "the scope's own group still lists a member, so the case is not the one under test: {own:?}"
    );
    assert!(
        populated.contains("populated 1"),
        "the kernel did not report the scope populated, so the test shows nothing: {populated:?}"
    );
    assert!(
        crate::cgroup_test_support::v2_path_of_cgroup_file(&member_group).ends_with("/nested"),
        "the member does not stand in the group below the scope: {member_group:?}"
    );
    let error: RunError = result.expect_err("a member that may still write is not a stopped run");
    let said: String = error.to_string();
    assert!(
        matches!(error, RunError::NotQuiescent { .. }),
        "a member below the scope was reported as another failure: {said}"
    );
    assert!(
        said.contains(&member.to_string()),
        "the refusal does not name the member below the scope ({member}): {said}"
    );
    assert!(
        said.contains("in nested"),
        "the refusal does not say that the member stands in a group below the scope: {said}"
    );
    assert!(
        said.contains("it is alive, so it can still write"),
        "the refusal does not say that the member may still write: {said}"
    );
    assert!(
        said.contains("a member of the scope could not be shown stopped"),
        "the refusal does not open by naming a member it could not show stopped: {said}"
    );
    assert!(
        !said.contains("not a process of this scope's own group"),
        "the refusal still says the member is not a process of the scope's own group instead of naming it: {said}"
    );
    drop(transaction);
}

/// Issue 6528's review,
/// Medium 1:
/// the listing of the members failed,
/// so the refusal must say that and must not say what its members can do.
/// A listing that could not be read is not a list of members that cannot write.
#[test]
fn a_refusal_whose_members_could_not_be_read_says_nothing_about_what_they_can_do() {
    this_test_needs_a_delegated_scope();
    let root = repository();
    let transaction = begin(root.path(), &[snapshot()], false).expect("begin");
    let journal: PathBuf = journal_dirs(root.path())
        .into_iter()
        .next()
        .expect("a journal");
    let ready: PathBuf = root.path().join("writer-ready");
    // The stop reports at once, so the listing is the report's own and the failure lands there.
    arm(Point::ContainmentStopStuck);
    arm(Point::ContainmentInspection);

    let result = output_within(
        Command::new("sh").args(["-c", &leave_a_writer(&ready)]),
        None,
        &bound(Duration::from_secs(60)),
    );

    let groups: String = journal.join("groups").display().to_string();
    assert_scope_record(&groups);
    let scope: PathBuf = scope_directory_of(&groups);
    let listed: String = fs::read_to_string(scope.join("cgroup.procs")).unwrap_or_default();
    clean_up(&scope);
    assert!(
        ready.exists() && !listed.trim().is_empty(),
        "no writer was left in the scope, so the test shows nothing"
    );
    let error: RunError = result.expect_err("a run whose members could not be read is not stopped");
    let said: String = error.to_string();
    assert!(
        said.contains("the scope's members could not be read"),
        "the refusal does not say that the members could not be read: {said}"
    );
    // What:     `.matches("members could not be read")` counts the times the message says the members could not be
    //           read.
    // Why:      The opening clause and the sentence are one message, so the fact is said once (issue 6528's second
    //           review, Low 1).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const saidAgain = said.split('members could not be read').length - 1;
    // ```
    let said_again: usize = said.matches("members could not be read").count();
    assert_eq!(
        said_again, 1,
        "the refusal says the members could not be read {said_again} times: {said}"
    );
    assert!(
        !said.contains("can still write") && !said.contains("can write nothing"),
        "the refusal says what the members it could not read can do: {said}"
    );
    drop(transaction);
}

/// Issue 6528's review,
/// Medium 1,
/// last case:
/// the scope vanished between the last `populated` read and the listing,
/// so the refusal must say its directory was gone and must not say anything about members it never read.
/// The window is too short to produce from outside
/// (a removal before that read makes the stop report the scope empty at once),
/// so a test build makes the listing find the scope gone,
/// and the test judges the words the refusal carries;
/// the member is a real one that still stands in the scope,
/// so the report is made of real facts.
#[test]
fn a_refusal_of_a_scope_that_was_gone_when_its_members_were_read_says_so() {
    this_test_needs_a_delegated_scope();
    let root = repository();
    let transaction = begin(root.path(), &[snapshot()], false).expect("begin");
    let journal: PathBuf = journal_dirs(root.path())
        .into_iter()
        .next()
        .expect("a journal");
    let ready: PathBuf = root.path().join("writer-ready");
    arm(Point::ContainmentStopStuck);
    arm(Point::ContainmentScopeGoneAtListing);

    let result = output_within(
        Command::new("sh").args(["-c", &leave_a_writer(&ready)]),
        None,
        &bound(Duration::from_secs(60)),
    );

    let groups: String = journal.join("groups").display().to_string();
    assert_scope_record(&groups);
    let scope: PathBuf = scope_directory_of(&groups);
    clean_up(&scope);
    assert!(
        ready.exists(),
        "no writer was left in the scope, so the test shows nothing"
    );
    assert!(
        !crate::failpoints::fires(Point::ContainmentScopeGoneAtListing),
        "the listing never ran, so the test shows nothing"
    );
    let error: RunError = result.expect_err("a run whose scope vanished is not stopped");
    let said: String = error.to_string();
    assert!(
        said.contains("directory was gone when its members were read"),
        "the refusal does not say the scope was gone when its members were read: {said}"
    );
    // What:     `.matches("directory was gone")` counts the times the message says the directory was gone.
    // Why:      The opening clause and the sentence are one message a person reads, so the fact is said once (issue
    //           6528's
    //           second review, Low 1).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const said = said.matches('directory was gone').count();
    // ```
    let directory_gone: usize = said.matches("directory was gone").count();
    assert_eq!(
        directory_gone, 1,
        "the refusal says the directory was gone {directory_gone} times: {said}"
    );
    assert!(
        !said.contains("can still write") && !said.contains("can write nothing"),
        "the refusal says what the members it never read can do: {said}"
    );
    // The listing checks that the directory is absent and not that this process still sees the parent the scope was
    // planned in, so the clause may not claim that no member is left to stop.
    assert!(
        said.contains("a directory that is gone also matches a scope that was never made"),
        "the refusal does not say that the absence it read was not verified: {said}"
    );
    assert!(
        !said.contains("so no member of it is left to stop"),
        "the refusal claims no member is left on an absence it did not verify: {said}"
    );
    drop(transaction);
}

/// The unit control of the distinction issue 6528 asks for:
/// the state of one process's threads tells a member that has exited from one that is alive,
/// and the case the stop's own comment warns about is never read as gone:
/// a leader that exited while another thread of the same process still runs can still write.
/// Each case is a real process this test started,
/// so no state is assumed from the text of a document.
#[test]
fn the_state_of_a_process_tells_an_exited_thread_from_a_live_one() {
    use crate::control_group_stop::LISTING_BOUND;
    use crate::control_group_stop::report::standing_of_within;
    let within_the_listing_bound = || {
        return Instant::now() + LISTING_BOUND;
    };
    // A process that runs: its threads are alive.
    let mut running: std::process::Child = Command::new("sleep")
        .arg("600")
        .spawn()
        .expect("starts a process that runs");
    let running_pid: i32 = i32::try_from(running.id()).expect("an id that fits");
    assert_eq!(
        standing_of_within(running_pid, within_the_listing_bound()),
        MemberStanding::Alive
    );
    running.kill().expect("kills the process that runs");
    running.wait().expect("reaps it");

    // A process whose leader exited while another thread of it lives: it can still write.
    let directory = scratch();
    let leader: PathBuf = crate::contain_counterexample_tests::compile_leader(directory.path());
    let ready: PathBuf = directory.path().join("worker");
    let mut leader_child: std::process::Child = Command::new(&leader)
        .arg(&ready)
        .spawn()
        .expect("starts the leader fixture");
    crate::cgroup_test_support::wait_until("the leader fixture's worker", &|| {
        return ready.exists();
    });
    let leader_pid: i32 = i32::try_from(leader_child.id()).expect("an id that fits");
    let leader_state: char = fs::read_to_string(format!("/proc/{leader_pid}/stat"))
        .expect("the leader's stat")
        .rsplit(')')
        .next()
        .expect("a state")
        .trim_start()
        .chars()
        .next()
        .expect("a letter");
    assert_eq!(
        leader_state, 'Z',
        "the fixture's leader is not a zombie, so the case shows nothing"
    );
    assert_eq!(
        standing_of_within(leader_pid, within_the_listing_bound()),
        MemberStanding::ThreadLives,
        "a leader that exited behind a live thread was not read as one that can still write"
    );
    leader_child.kill().expect("kills the leader fixture");
    leader_child.wait().expect("reaps it");

    // A process that has exited and is not reaped yet: it can write nothing.
    let mut ending: std::process::Child = Command::new("sleep")
        .arg("0.1")
        .spawn()
        .expect("starts a process that ends");
    let ending_pid: i32 = i32::try_from(ending.id()).expect("an id that fits");
    crate::cgroup_test_support::wait_until("the process's end without its reaping", &|| {
        return standing_of_within(ending_pid, within_the_listing_bound())
            == MemberStanding::Exited;
    });
    assert!(!MemberStanding::Exited.can_still_write());
    ending.wait().expect("reaps it");
    assert_eq!(
        standing_of_within(ending_pid, within_the_listing_bound()),
        MemberStanding::Gone,
        "a reaped process was not read as gone"
    );

    // A number that names no process this one can see, which is how `cgroup.procs` writes a process of another pid namespace,
    // is never read as gone: it is not proven to hold nothing.
    let unseeable: MemberStanding = standing_of_within(0, within_the_listing_bound());
    assert!(
        unseeable.can_still_write() && unseeable.text().contains("another pid namespace"),
        "a listed number that names no visible process was read as gone: {}",
        unseeable.text()
    );
}

/// A report of a scope that was not shown empty,
/// built from the facts a case names.
fn report_of(
    populated: Option<bool>,
    listing: Listing,
) -> StopReport {
    return StopReport::new(QUIESCE_BOUND, false, populated, listing);
}

/// A member in the scope's own group.
fn at_home(
    pid: i32,
    standing: MemberStanding,
) -> MemberListing {
    return MemberListing {
        pid,
        below: None,
        standing,
    };
}

/// A member in a group below the scope,
/// by that group's path below the scope.
fn below(
    pid: i32,
    group: &str,
    standing: MemberStanding,
) -> MemberListing {
    return MemberListing {
        pid,
        below: Some(group.to_string()),
        standing,
    };
}

/// The control of the sentence a refusal carries:
/// it states how long the stop waited,
/// names every member that was left with its state and the group it stands in,
/// and says which of them can still write.
/// The report is built from the same facts the stop hands it,
/// so the words are the stop's own reading and not a second one.
#[test]
fn the_sentence_of_a_report_states_the_wait_and_the_state_of_every_member() {
    let report: StopReport = report_of(
        Some(true),
        Listing::Read(vec![
            at_home(4242, MemberStanding::Alive),
            at_home(4243, MemberStanding::Exited),
            below(4244, "nested", MemberStanding::Alive),
        ]),
    );

    let said: String = report.sentence(Path::new("/sys/fs/cgroup/a.scope"));

    assert!(
        said.contains(&format!("{:?}", QUIESCE_BOUND)),
        "the sentence does not state the time the stop waited: {said}"
    );
    assert!(
        said.contains("4242") && said.contains("it is alive, so it can still write"),
        "the sentence does not name the live member with its state: {said}"
    );
    assert!(
        said.contains("4243")
            && said.contains("it has exited and only waits to be reaped, so it can write nothing"),
        "the sentence does not tell the exited member from the live one: {said}"
    );
    assert!(
        said.contains("4244 in nested"),
        "the sentence does not say which group below the scope the member stands in: {said}"
    );
    assert!(
        said.contains("/sys/fs/cgroup/a.scope"),
        "the sentence does not name the scope: {said}"
    );
    assert!(
        matches!(
            report.leftover(),
            crate::control_group_stop::report::Leftover::Writer
        ),
        "a report with a live member was read as one that cannot still write"
    );
    let unknown: MemberStanding = MemberStanding::Unknown("the read failed".to_string());
    assert!(unknown.can_still_write());
    assert!(
        unknown.text().contains("may still write"),
        "an unreadable member was read as one that cannot write: {}",
        unknown.text()
    );
}

/// Issue 6528's review,
/// Low 5:
/// a listing whose members all ended says so,
/// and the refusal does not claim a member that can still write.
#[test]
fn a_refusal_whose_members_all_ended_says_no_member_it_listed_can_still_write() {
    let report: StopReport = report_of(
        Some(true),
        Listing::Read(vec![
            at_home(5001, MemberStanding::Gone),
            at_home(5002, MemberStanding::Exited),
        ]),
    );
    let said: String = report.sentence(Path::new("/sys/fs/cgroup/b.scope"));

    assert_eq!(
        report.headline(),
        "every group of the scope was read, and no member it listed can still write"
    );
    assert!(
        said.contains("it listed 2 members: 5001 (it has ended and been reaped, so it can write nothing), 5002"),
        "the sentence does not name both members that ended: {said}"
    );
}

/// Issue 6528's review,
/// Medium 1:
/// a listing that read every group and found no member says that,
/// and the refusal does not say what such a member can do.
#[test]
fn a_refusal_that_listed_no_member_says_so() {
    let report: StopReport = report_of(Some(true), Listing::Read(Vec::new()));
    let said: String = report.sentence(Path::new("/sys/fs/cgroup/c.scope"));

    assert_eq!(
        report.headline(),
        "every group of the scope was read, and none of them listed a member"
    );
    // What:     `said` is the sentence that follows that opening clause, and it may not say the same thing again.
    // Why:      The two clauses are one message, so the listing that found no member is said once (issue 6528's
    //           second review, Low 1).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const saysItAgain = said.includes('listed no member');
    // ```
    let says_it_again: bool = said.contains("listed no member");
    assert!(
        !says_it_again,
        "the sentence says again what the opening clause says, that no member was listed: {said}"
    );
    assert!(
        said.contains("the kernel last reported it populated"),
        "the sentence does not say what the kernel last reported: {said}"
    );
    assert!(
        !said.contains("can still write") && !said.contains("can write nothing"),
        "the sentence says what a member it did not read can do: {said}"
    );
}

/// Issue 6528's review,
/// Low 4:
/// a listing that was cut at its own bound says which bound it hit and names what it read before that,
/// so a member it never reached is not counted as one that cannot write.
#[test]
fn a_refusal_whose_listing_was_cut_states_the_bound_it_hit() {
    use crate::control_group_stop::LISTING_BOUND;
    let cut: StopReport = report_of(Some(true), Listing::Cut(Vec::new()));
    let cut_said: String = cut.sentence(Path::new("/sys/fs/cgroup/d.scope"));
    assert_eq!(
        cut.headline(),
        format!("the listing of the scope's members stopped at its own bound of {LISTING_BOUND:?}")
    );
    assert!(
        cut_said.contains("no member was read"),
        "the sentence does not say the cut kept the listing from reading one member: {cut_said}"
    );

    // A listing cut after it read one member that had ended names it and still says the rest were not read.
    let partly: StopReport = report_of(
        Some(true),
        Listing::Cut(vec![at_home(6001, MemberStanding::Gone)]),
    );
    let partly_said: String = partly.sentence(Path::new("/sys/fs/cgroup/e.scope"));
    assert!(
        partly_said.contains("it listed 1 member: 6001"),
        "the sentence does not name the member it read before the cut: {partly_said}"
    );
}

/// Issue 6528's review,
/// Low 3:
/// a scope whose absence was verified is worded as absent,
/// never as a kernel that reported it empty,
/// and no wait is stated for it.
#[test]
fn a_scope_proved_absent_is_worded_as_gone_and_not_as_the_kernel_speaking() {
    let report: StopReport = StopReport::absent(Duration::from_micros(12));
    let said: String = report.sentence(Path::new("/sys/fs/cgroup/f.scope"));

    assert!(
        said.contains("was gone when the stop looked, and its absence was verified"),
        "the sentence does not say the scope's directory was gone: {said}"
    );
    assert!(
        !said.contains("kernel") && !said.contains("waited"),
        "the sentence claims a word or a wait the kernel never gave: {said}"
    );
    assert!(report.empty(), "a report of an absent scope is not empty");
}

/// The control of the sentence a clean-up fails with when a group below the scope did not empty (issue 6650):
/// it names what the `cgroup.kill` write answered,
/// and the state of every process the group still lists,
/// so "the kill never arrived" and "the member was slow to leave" are told apart.
/// Why it is a control and not a comment:
/// the control of issue 6650 failed at its twenty-second bound in four of the ten whole-suite runs on record,
/// and its message named neither the write's answer nor the members left
/// (a same-vendor second read of `0.1.5-alpha.18`,
/// 2026-11-28).
/// The group here is a plain directory holding a `cgroup.procs` file,
/// because the read under control is a read of that file and of `/proc`,
/// and the bound is fifty milliseconds because the subject is the message and not the wait.
/// The group holds a directory where the kernel's `cgroup.kill` file would be,
/// so the write is refused and the refusal's own words are part of the message.
/// The three members are the three kinds a reader has to tell apart:
/// this test's own process,
/// which is alive;
/// a child that has exited and is not reaped,
/// so it is a zombie;
/// and an id no process of this machine can have,
/// since the kernel hands out no such id.
#[test]
fn a_nested_group_that_did_not_empty_names_the_kill_s_answer_and_each_member_left() {
    // The fixture directory of this control.
    let directory = scratch();
    // What:     `group` is the directory that stands for the group below a scope: it holds a `cgroup.procs` file and
    //           no `cgroup.kill`.
    // Why:      A plain directory is what makes the kill's write fail, and the failure's own words are part of the
    //           message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const group = path.join(dir, 'a-group-that-did-not-empty')
    // ```
    let group: PathBuf = directory.path().join("a-group-that-did-not-empty");
    fs::create_dir(&group).expect("make the group");
    // What:     `directory` at `cgroup.kill`'s own name is what makes the write a kernel would take here be refused.
    // Why:      A refusal is the first case the message has to name, and its own words are what a reader needs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(path.join(group, 'cgroup.kill'))
    // ```
    fs::create_dir(group.join("cgroup.kill"))
        .expect("make a directory where the kernel's kill file would be");
    // What:     `live` is a member that is alive: this test's own process, whose state the message must read as able
    //           to write.
    // Why:      A kill that did not take a member is the case the message exists for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const live = process.pid
    // ```
    let live: u32 = std::process::id();
    // What:     `exited` is a child that ends at once and is not reaped until this control has read the message, so
    //           it is a zombie
    //           of this test while the message is built, and nothing is left behind afterwards.
    // Why:      A member that has exited and waits to be reaped is the "slow to leave" case the old message could
    //           not name,
    //           and only a parent that has not waited yet can show it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const exited = spawn('true')   // and only wait for it at the end
    // ```
    let mut exited: Child = Command::new("true")
        .spawn()
        .expect("start a member that exits at once");
    // The id the kernel gave that child.
    let exited_id: u32 = exited.id();
    // What:     `gone` is an id no process of this machine can have, because the kernel hands out no id that wide.
    // Why:      A group's listing can lag behind a member that has left, and the message must say so rather than
    //           print an id alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gone = 0xFFFFFFFF
    // ```
    let gone: u32 = u32::MAX;
    // What:     `format!` is the listing the kernel would write: one process id per line.
    // Why:      The read under control takes the file as the kernel's own list, so the fixture writes exactly that
    //           shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(path.join(group, 'cgroup.procs'), `${live}\n${exitedId}\n${gone}\n`)
    // ```
    let listing: String = format!("{live}\n{exited_id}\n{gone}\n");
    fs::write(group.join("cgroup.procs"), listing).expect("write the group's listing");
    // What:     `events` is the kernel's own record of the group: a group it counts a member in reads `populated 1`.
    // Why:      The message must quote the word the kernel gives the group, and a group whose listing is not empty
    //           is the state the
    //           kernel writes `populated 1` for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(path.join(group, 'cgroup.events'), 'populated 1\nfrozen 0\n')
    // ```
    let events: &str = "populated 1\nfrozen 0\n";
    fs::write(group.join("cgroup.events"), events).expect("write the group's own events");
    // What:     `showed` says whether the child has really become a zombie before the message is built.
    // Why:      A child that is still running would be read as alive, and the control would then say nothing about a
    //           zombie.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const showed = waitUpTo(10_000, () => readFileSync(`/proc/${exitedId}/stat`, 'utf8').includes(') Z '))
    // ```
    let showed: bool = wait_up_to(Duration::from_secs(10), &|| {
        return fs::read_to_string(format!("/proc/{exited_id}/stat"))
            .is_ok_and(|stat| return stat.contains(") Z "));
    });
    assert!(
        showed,
        "the member that exited never showed as a zombie, so this control would say nothing about one"
    );
    // What:     `outcome` is the clean-up's failure, caught so the message it leaves can be read.
    // Why:      The message is the subject, and a test that failed on it would not print it to a reader.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let outcome: unknown
    // try { emptyTheNestedGroup(group, group, 50) } catch (error) { outcome = error }
    // ```
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        empty_the_nested_group(&group, &group, Duration::from_millis(50));
    }));
    // What:     `failed` is that panic's payload, which a group that still lists a live process must leave.
    // Why:      A clean-up that returned here would have waited out a listing it could read, which the fixture never
    //           writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failed = outcome ?? panic('the clean-up did not fail on a group that lists a live process')
    // ```
    let failed =
        outcome.expect_err("the clean-up did not fail on a group that lists a live process");
    // What:     `said` is the message that payload carries.
    // Why:      Every assertion below is about the words a reader of a failing run would see.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const said = String(failed)
    // ```
    let said: String = match failed.downcast_ref::<String>() {
        Some(text) => text.to_string(),
        None => panic!("the failure is not a message this control can read"),
    };
    assert!(
        said.contains("was refused"),
        "the message does not say what the write of cgroup.kill answered: {said}"
    );
    assert!(
        said.contains("cgroup.kill"),
        "the message does not name the write that was refused: {said}"
    );
    assert!(
        said.contains(&format!("{live} is alive, so the kill did not take it")),
        "the message does not name the live member as one the kill did not take: {said}"
    );
    assert!(
        said.contains(&format!("{exited_id} has exited and waits to be reaped")),
        "the message does not name the member that exited as one that was leaving: {said}"
    );
    assert!(
        said.contains(&format!("{gone} has no process any more")),
        "the message does not say that an id the group still lists has no process behind it: {said}"
    );
    assert!(
        said.contains(&group.display().to_string()),
        "the message does not name the group that did not empty: {said}"
    );
    // What:     `records` is the clause of the message that quotes the group's own two files.
    // Why:      A reader has to be able to see the kernel's `populated` word and the ids the group listed, because
    //           those two are what tell a group the kernel still counts from one a member left (issue 6650).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(said.includes(`its own records: cgroup.events: ${JSON.stringify(events)}`))
    // ```
    let records: String = format!("its own records: cgroup.events: {events:?}");
    assert!(
        said.contains(&records),
        "the message does not quote the kernel's own word about the group: {said}"
    );
    assert!(
        said.contains("cgroup.procs: "),
        "the message does not quote the ids the group listed: {said}"
    );
    println!("the clean-up failed with: {said}");
    // What:     `wait()` reaps the member that had exited, so the zombie this control read is gone when it ends.
    // Why:      A zombie is the state under control, not something a test may leave behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await exited.wait()
    // ```
    exited.wait().expect("reap the member that had exited");
}

/// The control of the read issue 6650's own failure was in (commit `15e117cae0`):
/// a group the kernel has taken away answers the read of its `cgroup.procs` with the error a removed group answers,
/// and the wait reads that as emptied instead of as a member that is still there.
/// Why it is a control and not a comment:
/// that one condition is the whole difference between this control returning at once and it spending the whole bound,
/// so a condition that reads a failed read as a member still there fails this control at its fifty-millisecond bound.
/// The group here is a path below a directory that exists,
/// so its listing answers `ENOENT`,
/// which is the answer the removal race gives when the directory has gone;
/// the other answer of that race,
/// `ENODEV` from a removed group's own file,
/// needs a real group and was probed on one
/// (`doc/what-a-nested-scopes-clean-up-waits-on-measured-2026-12-10.md`).
#[test]
fn a_group_the_kernel_took_away_reads_as_emptied() {
    // The fixture directory of this control.
    let directory = scratch();
    // What:     `scope` is a directory that stands for the scope, and no `nested` below it is ever made.
    // Why:      The read under control has to fail with the error of a group that is gone, and a path that was never made
    //           answers exactly that.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scope = path.join(dir, 'a-scope-whose-group-is-gone.scope')
    // ```
    let scope: PathBuf = directory.path().join("a-scope-whose-group-is-gone.scope");
    fs::create_dir(&scope).expect("make the scope's directory");
    let nested: PathBuf = scope.join("nested");
    // What:     `refusal` is what the read of the gone group's listing answers.
    // Why:      The control shows nothing unless the case is the failing read it exists for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refusal = readFileSync(path.join(nested, 'cgroup.procs'), 'utf8')   // throws
    // ```
    let refusal: std::io::Error =
        fs::read_to_string(nested.join("cgroup.procs")).expect_err("the group is gone");
    assert_eq!(
        refusal.kind(),
        std::io::ErrorKind::NotFound,
        "the read does not answer the error a group that is gone answers: {refusal}"
    );
    // What:     `empty_the_nested_group` is the wait this control judges, and it returns at once when the failed read is
    //           read as emptied.
    // Why:      A wait that reads the failure as a member still there panics at this bound, which is the red state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // emptyTheNestedGroup(scope, nested, 50)
    // ```
    empty_the_nested_group(&scope, &nested, Duration::from_millis(50));
}

/// The control of the sentence a clean-up fails with when the group below the scope could not be removed (issue 6650):
/// it names the last refusal the removal gave,
/// the bound it hit,
/// and the group's own `cgroup.events` and `cgroup.procs`.
/// Why it is a control and not a comment:
/// the removal wait used to fail with the group's path alone,
/// which said neither why the kernel refused the removal nor whether it still counted anything in the group.
/// The group here is a plain directory holding a subdirectory,
/// because a removal is refused on exactly that state in a real cgroup as well:
/// the kernel removes a group's directory only once nothing is below it,
/// and the bound is fifty milliseconds because the subject is the message and not the wait.
#[test]
fn a_nested_group_that_could_not_be_removed_names_the_refusal_and_the_group_s_state() {
    // The fixture directory of this control.
    let directory = scratch();
    // What:     `group` is the directory that stands for the group below a scope: it holds the two records a real
    //           group holds.
    // Why:      The read under control is a read of those two files, so the fixture writes the shape the kernel writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const group = path.join(dir, 'a-group-that-could-not-be-removed')
    // ```
    let group: PathBuf = directory.path().join("a-group-that-could-not-be-removed");
    fs::create_dir(&group).expect("make the group");
    // What:     `below` is the directory that keeps the removal from going through.
    // Why:      A removal the kernel takes is the state that must not reach the message, so the fixture makes one it
    //           refuses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(path.join(group, 'a-group-below-it'))
    // ```
    fs::create_dir(group.join("a-group-below-it")).expect("make a group below it");
    // What:     `events` is the kernel's record of a group it counts a member in.
    // Why:      The message has to quote it, and the state that makes a removal wait is a group the kernel has not
    //           freed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(path.join(group, 'cgroup.events'), 'populated 1\nfrozen 0\n')
    // ```
    let events: &str = "populated 1\nfrozen 0\n";
    fs::write(group.join("cgroup.events"), events).expect("write the group's own events");
    // What:     `listing` is a listing the kernel would write for a group that holds this test's process.
    // Why:      A group the kernel counts a member in lists one, and the message quotes the ids it read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(path.join(group, 'cgroup.procs'), `${process.pid}\n`)
    // ```
    let listing: String = format!("{}\n", std::process::id());
    fs::write(group.join("cgroup.procs"), listing).expect("write the group's listing");
    // What:     `outcome` is the clean-up's failure, caught so the message it leaves can be read.
    // Why:      The message is the subject, and a test that failed on it would not print it to a reader.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let outcome: unknown
    // try { removeANestedGroup(group, 50) } catch (error) { outcome = error }
    // ```
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        remove_a_nested_group(&group, Duration::from_millis(50));
    }));
    // What:     `failed` is that panic's payload, which a group that holds a directory must leave.
    // Why:      A clean-up that returned here would have removed a directory the kernel refuses to remove.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failed = outcome ?? panic('the clean-up removed a group that holds a directory')
    // ```
    let failed = outcome.expect_err("the clean-up removed a group that holds a directory");
    // What:     `said` is the message that payload carries.
    // Why:      Every assertion below is about the words a reader of a failing run would see.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const said = String(failed)
    // ```
    let said: String = match failed.downcast_ref::<String>() {
        Some(text) => text.to_string(),
        None => panic!("the failure is not a message this control can read"),
    };
    assert!(
        said.contains("could not be removed at the bound of 50ms"),
        "the message does not state the bound the removal hit: {said}"
    );
    assert!(
        said.contains(&group.display().to_string()),
        "the message does not name the group that could not be removed: {said}"
    );
    assert!(
        said.contains("the last attempt was refused") && said.contains("os error"),
        "the message does not quote the removal's own refusal: {said}"
    );
    // What:     `records` is the clause of the message that quotes the group's own two files.
    // Why:      The kernel's `populated` word is what says whether the group is one it has not freed, which is the
    //           state that makes a
    //           removal wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(said.includes(`its own records: cgroup.events: ${JSON.stringify(events)}`))
    // ```
    let records: String = format!("its own records: cgroup.events: {events:?}");
    assert!(
        said.contains(&records) && said.contains("cgroup.procs: "),
        "the message does not quote the group's own records: {said}"
    );
    println!("the removal failed with: {said}");
}

/// The control of the sentence a clean-up fails with when the scope's directory did not go (issue 6650):
/// it states the bound it hit,
/// names the unit,
/// quotes what the manager answered the stop it asked for,
/// quotes the state the manager reports the unit in,
/// and quotes the directory's own `cgroup.events` and `cgroup.procs`.
/// Why it is a control and not a comment:
/// the wait for the scope used to fail with the directory's path alone,
/// so a reader could not tell a stop the manager refused from a stop job it had not finished,
/// and had to ask the manager by hand.
/// The directory here is a plain one that nothing removes,
/// and the unit named is one no test made,
/// so the manager's own answer is a real answer about an absent unit.
/// The bound is fifty milliseconds because the subject is the message and not the wait.
#[test]
fn a_scope_that_did_not_go_names_the_manager_s_answer_and_the_scope_s_state() {
    this_test_needs_a_delegated_scope();
    // What:     `route` names the manager the question is asked of.
    // Why:      The message quotes the manager's own words, and only the host's route names the program that has them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const route = delegatedRoute()
    // ```
    let route: Route = delegated_route();
    // The fixture directory of this control.
    let directory = scratch();
    // What:     `scope` is the directory that stands for a scope the manager has not freed.
    // Why:      The wait under control is a wait for that directory, so the fixture makes one nothing removes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scope = path.join(dir, 'a-scope-that-did-not-go.scope')
    // ```
    let scope: PathBuf = directory.path().join("a-scope-that-did-not-go.scope");
    fs::create_dir(&scope).expect("make the scope's directory");
    // What:     `events` is the kernel's record of a group that holds nothing.
    // Why:      A scope whose members are gone reads `populated 0`, and the message must quote it beside the
    //           manager's words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(path.join(scope, 'cgroup.events'), 'populated 0\nfrozen 0\n')
    // ```
    let events: &str = "populated 0\nfrozen 0\n";
    fs::write(scope.join("cgroup.events"), events).expect("write the scope's own events");
    fs::write(scope.join("cgroup.procs"), "").expect("write the scope's empty listing");
    // What:     `retired` is what the manager answered the stop of a unit no test made: it does not load it, so
    //           nothing was stopped.
    // Why:      That is a real answer the message has to quote, and a test that passed another would judge words no
    //           manager said.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const retired = 'already-not-loaded'
    // ```
    let retired: Result<StopAnswer, String> = Ok(StopAnswer::AlreadyNotLoaded);
    // What:     `outcome` is the clean-up's failure, caught so the message it leaves can be read.
    // Why:      The message is the subject, and a test that failed on it would not print it to a reader.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let outcome: unknown
    // try { waitForTheScopeToBeGone(scope, route.systemctl, retired, 50) } catch (error) { outcome = error }
    // ```
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        wait_for_the_scope_to_be_gone(
            &scope,
            &route.systemctl,
            &retired,
            Duration::from_millis(50),
        );
    }));
    // What:     `failed` is that panic's payload, which a directory that stays must leave.
    // Why:      A clean-up that returned here would have found a scope gone that nothing removed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failed = outcome ?? panic('the clean-up found a scope gone that nothing removed')
    // ```
    let failed = outcome.expect_err("the clean-up found a scope gone that nothing removed");
    // What:     `said` is the message that payload carries.
    // Why:      Every assertion below is about the words a reader of a failing run would see.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const said = String(failed)
    // ```
    let said: String = match failed.downcast_ref::<String>() {
        Some(text) => text.to_string(),
        None => panic!("the failure is not a message this control can read"),
    };
    assert!(
        said.contains("was still there at the bound of 50ms"),
        "the message does not state the bound the scope hit: {said}"
    );
    assert!(
        said.contains("a-scope-that-did-not-go.scope"),
        "the message does not name the unit the manager was asked about: {said}"
    );
    assert!(
        said.contains("the unit had already been collected"),
        "the message does not quote what the manager answered the stop: {said}"
    );
    assert!(
        said.contains("systemctl --user show a-scope-that-did-not-go.scope"),
        "the message does not name the question it asked the manager: {said}"
    );
    assert!(
        said.contains("the unit reports"),
        "the message does not quote the state the manager reports the unit in: {said}"
    );
    // What:     `records` is the clause of the message that quotes the directory's own two files.
    // Why:      The kernel's `populated` word is the one fact no question to the manager can show.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(said.includes(`its own records: cgroup.events: ${JSON.stringify(events)}`))
    // ```
    let records: String = format!("the scope's own records: cgroup.events: {events:?}");
    assert!(
        said.contains(&records) && said.contains("cgroup.procs: "),
        "the message does not quote the scope's own records: {said}"
    );
    println!("the scope's wait failed with: {said}");
}

/// What the pending-signal masks of one thread's record decide:
/// a member is held only when `SIGKILL` is in the thread's own mask (`SigPnd`) or in the process's shared one
/// (`ShdPnd`),
/// and a mask that is not there or not hexadecimal is an unreadable record and never a stop that is not pending.
/// Why:
/// The two facts that tell a member the kernel is holding from one that will act on the stop are the state letter
/// and these masks,
/// and only the second can be stated without a stalled disk:
/// the kernel puts a signal in `ShdPnd` when it is sent to the process and in `SigPnd` when it is sent to the thread.
/// The two lines below were read from this machine on 2026-11-30,
/// from a process that blocked `SIGUSR1` (`signal` 10,
/// bit `0x200`) and sent it to itself,
/// and then to its own thread:
/// the process-directed send left `ShdPnd: 0000000000000200` and `SigPnd: 0000000000000000`,
/// and the thread-directed send left `SigPnd: 0000000000000200` and `ShdPnd: 0000000000000000`
/// (the same run also printed `State: R (running)` and `SigBlk: 0000000000000200`).
/// The `SIGKILL` masks below are not a program's output:
/// they are the same bit arithmetic,
/// `1 << (9 - 1)`,
/// which the captured `0x200` for signal 10 fixes.
#[test]
fn the_pending_masks_decide_that_the_stop_is_pending_for_a_member() {
    use crate::control_group_stop::report::members::stop_is_pending;
    // A stop sent to the process: the kernel queues it for the whole process.
    assert!(
        stop_is_pending("Name:\tsleep\nState:\tD (disk sleep)\nSigPnd:\t0000000000000000\nShdPnd:\t0000000000000100\n")
            .expect("a record with both masks"),
        "a member whose shared mask carries the stop was not read as one it is pending for"
    );
    // A stop taken up by one thread of the process.
    assert!(
        stop_is_pending("SigPnd:\t0000000000000100\nShdPnd:\t0000000000000000\n")
            .expect("a record with both masks"),
        "a member whose thread mask carries the stop was not read as one it is pending for"
    );
    // Another signal pending, and no stop: a member in a disk wait that nothing has killed is not one this wait waits for.
    assert!(
        !stop_is_pending("SigPnd:\t0000000000000200\nShdPnd:\t0000000000000000\n")
            .expect("a record with both masks"),
        "a member with another signal pending was read as one the stop is pending for"
    );
    assert!(
        !stop_is_pending("SigPnd:\t0000000000000000\nShdPnd:\t0000000000000000\n")
            .expect("a record with both masks"),
        "a member with nothing pending was read as one the stop is pending for"
    );
    // A record with no mask line, and one whose mask is not a number, are unreadable rather than empty.
    assert!(
        stop_is_pending("State:\tD (disk sleep)\n").is_err(),
        "a record with no pending-signal mask was read as a stop that is not pending"
    );
    assert!(
        stop_is_pending("SigPnd:\tnot-a-mask\nShdPnd:\t0000000000000000\n").is_err(),
        "a mask that is not hexadecimal was read as a mask"
    );
}
