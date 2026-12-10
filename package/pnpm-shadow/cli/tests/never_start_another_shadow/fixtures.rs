//! What:
//! The disposable `PATH` a `tests/never_start_another_shadow.rs` test builds:
//! shadow copies of another version,
//! a launcher with or without a record,
//! a real tool script,
//! and the command that starts one link through that `PATH`.
//! Why:
//! Every test differs only in what it puts on the `PATH`,
//! so one set of builders keeps the arrangements identical and the copies cheap.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function copyOfAnotherVersion(target: string): void { /* change the version text inside a copy */ }
//! function commandFor(link: string, folders: string[]): Command { /* bare PATH of shadow, launchers, real */ }
//! ```

/// Imports the file helpers that build the copies and records.
use std::fs;
/// Imports the executable-mode helper.
use std::os::unix::fs::PermissionsExt;
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the child-process builder the command helpers return.
use std::process::Command;

/// The built shadow.
pub(crate) const SHADOW_EXECUTABLE: &str = env!("CARGO_BIN_EXE_pnpm-shadow");

/// The file name of the shadow program inside each folder of copies.
pub(crate) const SHADOW_FILE: &str = "pnpm-shadow";

/// The tool the shadow shadows.
pub(crate) const TOOL: &str = "pnpm";

/// The arguments of a run that the shadow passes straight to the real tool:
/// a command word that makes no manifest warning and names no version or help word,
/// so the shadow replaces itself with the real tool.
pub(crate) const PASS_THROUGH_ARGUMENTS: &[&str] = &["run", "task"];

/// The name of the environment variable the arrival marker travels in (`src/shadow_identity.rs`).
pub(crate) const ARRIVAL_VARIABLE: &str = "MONOCHROMATIC_SHADOW_STARTED_BY";

/// The version the built shadow carries,
/// which the copies below change.
pub(crate) const OWN_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Copies a program and keeps it executable.
pub(crate) fn copy_program(
    source: &Path,
    target: &Path,
) {
    fs::create_dir_all(target.parent().expect("a parent folder")).expect("make the folder");
    fs::copy(source, target).expect("copy the program");
    fs::set_permissions(target, fs::Permissions::from_mode(0o755)).expect("make it executable");
}

/// A copy of the shadow that names another version:
/// the version text inside it changes in place,
/// so the copy is a different file with a different identity text,
/// as an older release would be.
pub(crate) fn copy_of_another_version(target: &Path) {
    let mut bytes: Vec<u8> = fs::read(SHADOW_EXECUTABLE).expect("read the shadow");
    let needle: &[u8] = OWN_VERSION.as_bytes();
    let mut other: Vec<u8> = needle.to_vec();
    let last: usize = other.len() - 1;
    other[last] = if other[last] == b'9' { b'8' } else { b'9' };
    let mut index: usize = 0;
    while index + needle.len() <= bytes.len() {
        if &bytes[index..index + needle.len()] == needle {
            bytes[index..index + needle.len()].copy_from_slice(&other);
            index += needle.len();
        } else {
            index += 1;
        }
    }
    fs::create_dir_all(target.parent().expect("a parent folder")).expect("make the folder");
    fs::write(target, bytes).expect("write the copy");
    fs::set_permissions(target, fs::Permissions::from_mode(0o755)).expect("make it executable");
}

/// A shadow link:
/// a symlink named after the tool,
/// to the shadow program of its folder.
pub(crate) fn link_as_tool(folder: &Path) -> PathBuf {
    let link: PathBuf = folder.join(TOOL);
    std::os::unix::fs::symlink(folder.join(SHADOW_FILE), &link).expect("make the shadow link");
    return link;
}

/// A script standing in for the real tool:
/// prints which tool answered and the arrival marker it was started with.
pub(crate) fn write_real_script(folder: &Path) {
    fs::create_dir_all(folder).expect("make the folder");
    fs::write(folder.join(TOOL), format!("#!/bin/sh\nprintf 'REAL {TOOL} %s\\n' \"$*\"\nprintf 'MARKER %s\\n' \"${ARRIVAL_VARIABLE}\"\n")).expect("write the script");
    fs::set_permissions(folder.join(TOOL), fs::Permissions::from_mode(0o755))
        .expect("make it executable");
}

/// What:
/// `pub(crate) const THE_RELEASE_THE_STAND_IN_COPIES: &str = "0.1.2";` names the published release.
/// Its PATH lookup is the one the stand-in below repeats.
/// Why:
/// The release is a fact about this fixture and not about the shadow under test,
/// and a notice the stand-in prints names it.
///
pub(crate) const THE_RELEASE_THE_STAND_IN_COPIES: &str = "0.1.2";

/// What:
/// `pub(crate) fn write_a_release_that_carries_no_identity(folder: &Path)` writes a `pnpm`.
/// It looks for the real tool as `0.1.2` did:
/// it reads `PNPM_SHADOW_GUARD`,
/// skips its own resolved path and every path that guard holds,
/// and takes the first remaining `pnpm` on `PATH`.
/// For `--version` it waits for pnpm,
/// prints its own notice unless the marker below it says an instance already did,
/// and leaves its notice marker for the instance above it.
/// Why:
/// A release before `0.1.3-alpha.1` carries no `.monochromatic_shadow_identity` section,
/// so the lookup cannot recognize it by its bytes,
/// and only the guard's list can keep it from choosing this shadow's link again (issue 6750).
/// A shell script carries no ELF section either,
/// and every program this fixture puts on `PATH` is a regular file,
/// so its own resolved path is the path it was found at.
///
pub(crate) fn write_a_release_that_carries_no_identity(folder: &Path) {
    fs::create_dir_all(folder).expect("make the folder");
    let script: String =
        STAND_IN_OF_AN_OLDER_RELEASE.replace("RELEASE_VERSION", THE_RELEASE_THE_STAND_IN_COPIES);
    fs::write(folder.join(TOOL), script).expect("write the stand-in");
    fs::set_permissions(folder.join(TOOL), fs::Permissions::from_mode(0o755))
        .expect("make the stand-in executable");
}

/// The stand-in of `0.1.2`'s lookup and notice handshake.
///
/// `RELEASE_VERSION` is replaced by the release this fixture copies.
/// Only shell builtins are used,
/// because the fixture's `PATH` holds the three `pnpm` programs and nothing else.
const STAND_IN_OF_AN_OLDER_RELEASE: &str = r#"#!/bin/sh
# A stand-in for pnpm-shadow RELEASE_VERSION: its PATH lookup reads PNPM_SHADOW_GUARD, skips its own resolved path and
# every path that guard holds, and takes the first remaining pnpm; --version waits for pnpm and prints the notice.
# It is a shell script, so it carries no .monochromatic_shadow_identity section.
#
# The release claims a notice marker by removing it. The stand-in only reads the marker: each run gets a runtime
# folder of its own, and no process number claims twice in one run, so no marker is read twice either.

newline='
'

# The resolved path a candidate names, resolving every folder on the way. The last segment stays as it is, and every
# program this fixture puts on PATH is a regular file, so that is the whole path.
canonicalize() {
  candidate_path=$1
  case "$candidate_path" in
    */*) candidate_dir=${candidate_path%/*}; candidate_name=${candidate_path##*/} ;;
    *) candidate_dir=.; candidate_name=$candidate_path ;;
  esac
  if [ -z "$candidate_dir" ]; then candidate_dir=/; fi
  resolved_dir=$(cd -P -- "$candidate_dir" 2>/dev/null && pwd -P) || resolved_dir=
  if [ -z "$resolved_dir" ]; then
    printf '%s' "$candidate_path"
    return
  fi
  if [ "$resolved_dir" = / ]; then
    printf '/%s' "$candidate_name"
  else
    printf '%s/%s' "$resolved_dir" "$candidate_name"
  fi
}

# Whether one resolved path is one line of the guard's list.
contains_line() {
  remaining=$1
  wanted=$2
  while [ -n "$remaining" ]; do
    case "$remaining" in
      *"$newline"*) line=${remaining%%"$newline"*}; remaining=${remaining#*"$newline"} ;;
      *) line=$remaining; remaining= ;;
    esac
    if [ "$line" = "$wanted" ]; then return 0; fi
  done
  return 1
}

own=$(canonicalize "$0")
skipped_list=
hops=0
outer=
meant=0
if [ -n "${PNPM_SHADOW_GUARD-}" ]; then
  rest=$PNPM_SHADOW_GUARD
  kind=${rest%%"$newline"*}
  rest=${rest#*"$newline"}
  guard_pid=${rest%%"$newline"*}
  rest=${rest#*"$newline"}
  guard_hops=${rest%%"$newline"*}
  rest=${rest#*"$newline"}
  skipped_list=$rest
  case "$kind" in
    e) [ "$guard_pid" = "$$" ] && meant=1 ;;
    s) [ "$guard_pid" = "$PPID" ] && meant=1 ;;
  esac
  if [ "$meant" = 1 ]; then
    hops=$guard_hops
    if [ "$kind" = s ]; then outer=$guard_pid; fi
  fi
fi
if [ "$hops" -ge 8 ]; then
  printf 'pnpm-shadow: stopped after %s hops\n' "$hops" >&2
  exit 126
fi

program=
old_ifs=$IFS
IFS=:
for directory in $PATH; do
  if [ -z "$directory" ]; then continue; fi
  candidate=$directory/pnpm
  if [ ! -f "$candidate" ] || [ ! -x "$candidate" ]; then continue; fi
  resolved=$(canonicalize "$candidate")
  if [ "$resolved" = "$own" ]; then continue; fi
  if contains_line "$skipped_list" "$resolved"; then continue; fi
  program=$candidate
  break
done
IFS=$old_ifs
if [ -z "$program" ]; then
  printf 'pnpm-shadow: no real pnpm found on PATH\n' >&2
  exit 127
fi
chosen=$(canonicalize "$program")

keep=0
if [ "$#" -eq 1 ]; then
  case "$1" in
    --version|-v|--help|-h|help) keep=1 ;;
  esac
fi
kind=e
if [ "$keep" = 1 ]; then kind=s; fi
new_hops=$((hops + 1))
if [ -n "$skipped_list" ]; then
  guard=$(printf '%s\n%s\n%s\n%s\n%s' "$kind" "$$" "$new_hops" "$skipped_list" "$chosen")
else
  guard=$(printf '%s\n%s\n%s\n%s' "$kind" "$$" "$new_hops" "$chosen")
fi
PNPM_SHADOW_GUARD=$guard
export PNPM_SHADOW_GUARD

if [ "$keep" = 0 ]; then
  exec "$program" "$@"
fi

runtime=
if [ -n "${XDG_RUNTIME_DIR-}" ]; then runtime=$XDG_RUNTIME_DIR; fi
marker=$runtime/pnpm-shadow-notice-$$
"$program" "$@"
status=$?
if [ "$status" -eq 0 ]; then
  printed_below=0
  if [ -n "$runtime" ] && [ -e "$marker" ]; then printed_below=1; fi
  if [ "$printed_below" = 0 ]; then
    printf 'pnpm-shadow RELEASE_VERSION, shadowing pnpm at %s\n' "$program"
  fi
  if [ -n "$runtime" ] && [ -n "$outer" ]; then
    : > "$runtime/pnpm-shadow-notice-$outer"
  fi
fi
exit $status
"#;

/// A scratch folder beside the build output.
pub(crate) fn scratch() -> tempfile::TempDir {
    std::fs::create_dir_all(env!("CARGO_TARGET_TMPDIR")).expect("make the scratch root");
    return tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a scratch directory");
}

/// The command that starts a shadow link with a bare environment and the given `PATH`,
/// with the arguments of a run that passes straight to the real tool.
pub(crate) fn command_for(
    link: &Path,
    path_folders: &[&Path],
) -> Command {
    // What:     This hands the same two arguments to the builder below, which every rule of the fixture keeps.
    // Why:      A test that only differs in what pnpm is asked to do reads as one call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return commandWithArguments(link, pathFolders, PASS_THROUGH_ARGUMENTS);
    // ```
    return command_with_arguments(link, path_folders, PASS_THROUGH_ARGUMENTS);
}

/// What:
/// `pub(crate) fn command_with_arguments(link: &Path, path_folders: &[&Path], arguments: &[&str]) -> Command`
/// is the command that starts a shadow link under the given arguments,
/// with an environment that holds nothing but the given `PATH`.
/// Why:
/// The route a shadow takes depends on its arguments:
/// a lone `--version` waits for pnpm,
/// and every other command line replaces the shadow in place;
/// so a test of both routes needs the arguments as a parameter;
/// the environment is cleared because a variable the test process inherited could steer the shadow.
pub(crate) fn command_with_arguments(
    link: &Path,
    path_folders: &[&Path],
    arguments: &[&str],
) -> Command {
    let path_variable: String = path_folders
        .iter()
        .map(|folder| {
            return folder.display().to_string();
        })
        .collect::<Vec<String>>()
        .join(":");
    let mut command: Command = Command::new(link);
    // The arguments the shadow passes on, unchanged, to the program it runs.
    command.args(arguments);
    command.current_dir(env!("CARGO_TARGET_TMPDIR"));
    // `env_clear()` removes every variable this test process holds, so only `PATH` is left to the shadow.
    command.env_clear();
    command.env("PATH", path_variable);
    return command;
}

/// The two lines the real script prints:
/// what ran and the marker it saw.
pub(crate) fn expected_first_line() -> String {
    return format!("REAL {TOOL} {}", PASS_THROUGH_ARGUMENTS.join(" "));
}
/// as `/proc/<pid>/stat` field 22 says it.
pub(crate) fn birth_of(pid: u32) -> String {
    let text: String = fs::read_to_string(format!("/proc/{pid}/stat")).expect("read the stat file");
    let after_name: &str = text
        .rsplit_once(')')
        .expect("the name ends with a bracket")
        .1;
    return after_name
        .split_whitespace()
        .nth(19)
        .expect("field 22")
        .to_string();
}
