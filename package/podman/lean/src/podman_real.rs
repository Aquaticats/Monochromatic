//! What:
//! The real Podman behind `PodmanApi`:
//! each call is one bounded `podman` run as the current user,
//! with its output parsed from JSON or plain lines.
//! Why:
//! Listing 4313 images took 209 s here (measured 2026-11-07),
//! so every call has its own deadline and a call that passes it is an error,
//! never a wait without end.
//! Nothing here forces an image or volume removal and nothing here runs as root;
//! a Buildah working container is removed with `podman rm --force` after a check that no build of this account runs,
//! because a leftover can stay mounted after its build ended.
//! The three refusals the first run met (2026-11-08,
//! `~/temp/agent/lean/first-podman.out`) are answered here:
//! the container list asks for the external Buildah working containers,
//! a removal names an image by every tag it carries rather than by its id,
//! and whether an image exists is asked with `podman image exists`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const realPodman = (limits: Limits): PodmanApi
//! ```

/// Child processes and time.
use std::{
    process::{
        Command,
        Output,
        Stdio,
    },
    time::Duration,
};

/// What:
/// `use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::output_capture::Capture;` imports two anonymous files that collect what a child writes.
/// Why:
/// A program that `podman` leaves behind cannot keep the read waiting,
/// as it could on a pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // child.stdout collected into a file
/// ```
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::output_capture::Capture;
/// What:
/// `use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::start_retry::RetryStart;` imports the trait that gives a command the start which tries again when the kernel is short of processes.
/// Why:
/// A full process table passes,
/// and a pass should not fail on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnRetrying } from 'starting-and-watching';
/// ```
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::start_retry::RetryStart;
/// What:
/// `use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;` imports the wait for a child that ends at a bound and kills it there.
/// Why:
/// No `podman` call may wait without end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Promise.race([child.exited, sleep(limit)])
/// ```
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
/// The cleanup's interface and records.
use crate::podman_cleanup::{
    Container,
    ContainerNow,
    Image,
    PodmanApi,
    Volume,
    builds_running,
};

/// How long a listing may take.
pub const LIST_LIMIT: Duration = Duration::from_secs(1_500);

/// How long one removal call may take.
pub const REMOVE_LIMIT: Duration = Duration::from_secs(900);

/// How long asking which image a reference names may take.
/// Why:
/// It is one `podman image inspect` of a name this run already listed,
/// so it answers in the time one lookup takes;
/// a bound far above that keeps the pass from waiting on a Podman that stopped answering.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INSPECT_LIMIT = 120_000;
/// ```
pub const INSPECT_LIMIT: Duration = Duration::from_secs(120);

/// What:
/// `impl Default for RealPodman` is Podman as the search path finds it.
/// Why:
/// A run uses the `podman` on its `PATH`,
/// as every other program it starts,
/// and a value every field of which has a default should say so as `Default` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const realPodman = (): RealPodman => ({ program: 'podman' });
/// ```
impl Default for RealPodman {
    /// What:
    /// `fn default() -> RealPodman` is Podman as the search path finds it.
    /// Why:
    /// `Default` needs a value built with no argument,
    /// and the one this type means is the program the run would start.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const realPodman = (): RealPodman => ({ program: 'podman' });
    /// ```
    fn default() -> RealPodman {
        return RealPodman::running(std::path::Path::new("podman"));
    }
}

/// What:
/// `fn short_id(text: &str) -> String` is an image id as the judgement holds it:
/// the first twelve characters with any `sha256:` prefix taken off.
/// Why:
/// The listing truncates every id to twelve characters,
/// and the inspect answer carries the whole id with its algorithm,
/// so a comparison of the two as they come would say every tag had moved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shortId = (text: string): string => text.trim().replace(/^sha256:/, '').slice(0, 12);
/// ```
fn short_id(text: &str) -> String {
    let trimmed: &str = text.trim();
    // What: `strip_prefix("sha256:")` removes the algorithm name Podman puts before a whole id.
    // Why: the listing has no such prefix, so a comparison of the two needs it gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bare = trimmed.startsWith('sha256:') ? trimmed.slice(7) : trimmed;
    // ```
    let bare: &str = trimmed.strip_prefix("sha256:").unwrap_or(trimmed);
    return bare.chars().take(12).collect();
}

/// What Podman is asked for the containers of any state:
/// `--all` covers the stopped ones,
/// and `--external` the Buildah working containers,
/// which a plain `podman ps --all` does not list (measured 2026-11-08,
/// buildah 1.45.1 and podman 6.1.3,
/// in a throwaway storage root).
/// `--format json` carries the image id,
/// creation time,
/// state and command of every row,
/// which tell a working container from a Podman-made one.
pub const CONTAINER_LIST_ARGUMENTS: [&str; 6] = [
    "ps",
    "--all",
    "--external",
    "--no-trunc",
    "--format",
    "json",
];

/// Real Podman.
/// What:
/// `program` is the `podman` this value runs.
/// Why:
/// a control of the reader runs a stand-in without touching the machine's own Podman,
/// and the program is the one thing the control has to choose (Low 8 of the alpha.21 read).
pub struct RealPodman {
    /// The `podman` program to run.
    program: std::path::PathBuf,
    /// Where the running-build question reads processes.
    proc_root: std::path::PathBuf,
}

/// Reads Podman's image and volume JSON rows.
mod parse_lists;
/// Re-exports the image and volume parsers.
pub use self::parse_lists::{
    parse_images,
    parse_volumes,
};
/// Reads Podman's container JSON rows.
mod parse_containers;
/// The calls about one stopped container.
mod stopped_containers;
/// Re-exports the container-list parser.
pub use self::parse_containers::parse_containers;

/// Real Podman as this account installs it.
impl RealPodman {
    /// What:
    /// `pub fn running(program: &Path) -> RealPodman` is the real reader run against the program given.
    /// Why:
    /// It is how a control gives the reader a stand-in instead of this machine's Podman.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const running = (program: string): RealPodman => ({ program });
    /// ```
    pub fn running(program: &std::path::Path) -> RealPodman {
        return RealPodman {
            program: program.to_path_buf(),
            proc_root: std::path::PathBuf::from("/proc"),
        };
    }

    /// What:
    /// `pub fn running_with_proc_root(program: &Path, proc_root: &Path) -> RealPodman` is the reader with a chosen procfs for the
    /// running-build question.
    /// Why:
    /// A control must not read this machine's processes,
    /// so it gives the reader a procfs it wrote.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const runningWithProcRoot = (program: string, procRoot: string): RealPodman => ({ program, procRoot });
    /// ```
    pub fn running_with_proc_root(
        program: &std::path::Path,
        proc_root: &std::path::Path,
    ) -> RealPodman {
        return RealPodman {
            program: program.to_path_buf(),
            proc_root: proc_root.to_path_buf(),
        };
    }
}

/// What:
///     `fn output_of(program, arguments, limit) -> Result<Output, String>` runs the program with no input,
///     keeps all it
///     writes in two anonymous files and answers how it ended.
///     `Err` is the failure side of `Result` and holds a sentence.
/// Why:
///     The whole output is read,
///     because a list cut short would not parse and nothing would ever be removed.
///     At `limit` the child is killed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function outputOf(program: string, args: string[], limit: number): Output // throws
/// ```
fn output_of(
    program: &std::path::Path,
    arguments: &[&str],
    limit: Duration,
) -> Result<Output, String> {
    // What: `format!` builds the call as a person would type it.
    // Why: a failure names the call it is about.
    let what: String = format!("podman {}", arguments.join(" "));
    let mut command: Command = Command::new(program);
    command.args(arguments);
    return collected(command, &what, limit);
}

/// What:
///     `collected` runs a built command with no input,
///     keeps all it writes and waits at most `limit`.
///     `mut command: Command` takes the command over and may change it.
/// Why:
///     The calls of `podman` and the one of `git` are bounded the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collected(command: Command, what: string, limit: number): Output // throws
/// ```
fn collected(
    mut command: Command,
    what: &str,
    limit: Duration,
) -> Result<Output, String> {
    // What: `.map_err(..)` turns an error into its text and `?` returns it at once.
    // Why: every failure here is reported as a sentence.
    let capture: Capture = Capture::new().map_err(|error| return format!("{what}: {error}"))?;
    let (standard_output, standard_error) = capture
        .stdio()
        .map_err(|error| return format!("{what}: {error}"))?;
    // What: `Stdio::null()` gives the child an input that is at its end from the start.
    // Why: a pass started by a timer has no terminal, and no call may wait for one.
    let child = command
        .stdin(Stdio::null())
        .stdout(standard_output)
        .stderr(standard_error)
        .spawn_retrying()
        .map_err(|error| return format!("{what}: {error}"))?;
    let status = match wait_within(child, limit) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::TimedOut => {
            return Err(format!(
                "{what} did not finish within {} s",
                limit.as_secs()
            ));
        }
        Err(error) => return Err(format!("{what}: {error}")),
    };
    // What: `usize::MAX` as the limit of the snapshot is every byte the child wrote.
    // Why: see this function's own reason.
    let captured = capture.snapshot(usize::MAX);
    return Ok(Output {
        status,
        stdout: captured.stdout,
        stderr: captured.stderr,
    });
}

/// What:
/// `fn run(arguments: &[&str], limit: Duration) -> Result<String, String>` runs `podman` with a deadline and returns standard output.
/// Why:
/// Every Podman call goes through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function run(args: string[], limit: number): string  // throws
/// ```
pub(crate) fn run(
    program: &std::path::Path,
    arguments: &[&str],
    limit: Duration,
) -> Result<String, String> {
    let output: Output = output_of(program, arguments, limit)?;
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).to_string());
    }
    return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
}

/// What:
///     `why_podman_cannot_be_used` runs `podman info` and answers why it failed,
///     or nothing.
/// Why:
///     A missing `podman` and one that refuses are said once,
///     before any list is asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whyPodmanCannotBeUsed(program: string): string | undefined
/// ```
pub fn why_podman_cannot_be_used(program: &std::path::Path) -> Option<String> {
    return run(
        program,
        &["info", "--format", "{{.Store.GraphRoot}}"],
        INSPECT_LIMIT,
    )
    .err();
}

/// What:
///     `repository_of` is the main checkout of the repository a folder lies in:
///     the parent of the Git directory all its
///     worktrees share,
///     which `git rev-parse --git-common-dir` names.
///     `?` returns a failed call's sentence at once.
/// Why:
///     The words of the current sources are read from the main checkout,
///     from whichever worktree a pass is started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repositoryOf(folder: string): string // throws
/// ```
pub fn repository_of(folder: &std::path::Path) -> Result<std::path::PathBuf, String> {
    let mut command: Command = Command::new("git");
    command
        .arg("-C")
        .arg(folder)
        .args(["rev-parse", "--path-format=absolute", "--git-common-dir"]);
    let output: Output = collected(command, "git rev-parse", INSPECT_LIMIT)?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    let shared: std::path::PathBuf =
        std::path::PathBuf::from(String::from_utf8_lossy(&output.stdout).trim_end_matches('\n'));
    return match shared.parent() {
        Some(found) => Ok(found.to_path_buf()),
        None => Err(String::from("git named no directory")),
    };
}

/// Podman through bounded `podman` runs.
impl PodmanApi for RealPodman {
    /// Lists every image row,
    /// one per tag.
    fn images(&self) -> Result<Vec<Image>, String> {
        return parse_images(&run(
            &self.program,
            &["images", "--all", "--format", "json"],
            LIST_LIMIT,
        )?);
    }

    /// Lists every container in any state,
    /// the Buildah working ones included.
    fn containers(&self) -> Result<Vec<Container>, String> {
        return parse_containers(&run(&self.program, &CONTAINER_LIST_ARGUMENTS, LIST_LIMIT)?);
    }

    /// Whether a build of this account is running now,
    /// read from the procfs at `proc_root`.
    fn builds_running(
        &self,
        deadline: &monochromatic_old_leftover_removal::deadline::Deadline,
    ) -> Result<bool, String> {
        return builds_running(
            &self.proc_root,
            rustix::process::geteuid().as_raw(),
            deadline,
        );
    }

    /// Lists the volumes no container uses.
    // What: `volume ls` with no filter lists every volume; `?` returns a failed call's sentence at once.
    // Why: a dry run looks among them for the ones only removed containers mount.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return parseVolumes(run(['volume', 'ls', '--format', 'json']));
    // ```
    fn all_volumes(&self) -> Result<Vec<Volume>, String> {
        return parse_volumes(&run(
            &self.program,
            &["volume", "ls", "--format", "json"],
            LIST_LIMIT,
        )?);
    }

    // What: `ps --all --filter volume=NAME` lists the containers that mount that volume; `format!` builds the filter.
    // Why: only when each of them would go does the volume go with them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return parseContainers(run(['ps', '--all', '--no-trunc', '--filter', `volume=${name}`, '--format', 'json']));
    // ```
    fn volume_users(
        &self,
        name: &str,
    ) -> Result<Vec<Container>, String> {
        let filter: String = format!("volume={name}");
        return parse_containers(&run(
            &self.program,
            &[
                "ps",
                "--all",
                "--no-trunc",
                "--filter",
                &filter,
                "--format",
                "json",
            ],
            LIST_LIMIT,
        )?);
    }

    fn dangling_volumes(&self) -> Result<Vec<Volume>, String> {
        return parse_volumes(&run(
            &self.program,
            &[
                "volume",
                "ls",
                "--filter",
                "dangling=true",
                "--format",
                "json",
            ],
            LIST_LIMIT,
        )?);
    }

    /// What:
    /// `fn image_id_of(&self, reference: &str) -> Result<Option<String>, String>` asks Podman which image a reference names now.
    /// Why:
    /// The judgement is made from a listing that may be up to `LIST_LIMIT` old,
    /// and a tag a build moved in between names another image than the one judged
    /// (Low 9 of the alpha.20 read).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// imageIdOf(reference: string): string | undefined
    /// ```
    fn image_id_of(
        &self,
        reference: &str,
    ) -> Result<Option<String>, String> {
        return match output_of(
            &self.program,
            &["image", "inspect", "--format", "{{.Id}}", reference],
            INSPECT_LIMIT,
        ) {
            Ok(output) if output.status.success() => {
                let text: String = short_id(&String::from_utf8_lossy(&output.stdout));
                return Ok(if text.is_empty() { None } else { Some(text) });
            }
            // What: `self.image_exists(reference)` asks the second question, and `== Ok(false)` is true only for "there is none".
            // Why: a reference that names no image now is no failure of the pass, it is an answer.
            // The inspect answer says so only in a sentence, and `podman image exists` says it with its exit status.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (this.imageExists(reference) === false) return undefined;
            // throw new Error(output.stderr.trim());
            // ```
            Ok(output) => {
                if self.image_exists(reference) == Ok(false) {
                    return Ok(None);
                }
                return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
            }
            Err(reason) => Err(reason),
        };
    }

    /// What:
    /// `fn image_exists(&self, reference: &str) -> Result<bool, String>` runs `podman image exists`.
    /// Status 0 is `Ok(true)`,
    /// status 1 `Ok(false)`,
    /// and every other end is an `Err` with what was said
    /// (podman-image-exists(1):
    /// 125 is an issue accessing the local storage,
    /// and podman 6.2.1 answers it for a name it cannot parse too).
    /// Why:
    /// The exit status is the answer Podman makes for programs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// imageExists(reference: string): boolean  // throws
    /// ```
    fn image_exists(
        &self,
        reference: &str,
    ) -> Result<bool, String> {
        return match output_of(
            &self.program,
            &["image", "exists", reference],
            INSPECT_LIMIT,
        ) {
            // What: `status.code()` is `Some(number)` for a program that exited and `None` for one a signal ended.
            // Why: only the two documented numbers are an answer about the image.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (status === 0) return true; if (status === 1) return false; throw new Error(...);
            // ```
            Ok(output) => match output.status.code() {
                Some(0) => Ok(true),
                Some(1) => Ok(false),
                _ => Err(format!(
                    "podman image exists ended with {}: {}",
                    output.status,
                    String::from_utf8_lossy(&output.stderr).trim()
                )),
            },
            Err(other) => Err(other.to_string()),
        };
    }

    /// The names an image carries now.
    /// Why:
    /// An image judged for having none may have been given one since the listing.
    fn names_of(
        &self,
        id: &str,
    ) -> Result<Vec<String>, String> {
        let said: String = run(
            &self.program,
            &["image", "inspect", "--format", "{{json .RepoTags}}", id],
            INSPECT_LIMIT,
        )?;
        return match serde_json::from_str::<Option<Vec<String>>>(said.trim()) {
            Ok(names) => Ok(names.unwrap_or_default()),
            Err(error) => Err(error.to_string()),
        };
    }

    /// The free room of the drive Podman's storage is on.
    /// Why:
    /// Images are removed before their day only while that drive is short of room,
    /// and only Podman knows where it stores.
    fn storage_room(&self) -> Option<monochromatic_old_leftover_removal::free_room::RoomBudget> {
        let said: String = run(
            &self.program,
            &["info", "--format", "{{.Store.GraphRoot}}"],
            INSPECT_LIMIT,
        )
        .ok()?;
        let storage: std::path::PathBuf = std::path::PathBuf::from(said.trim());
        let total: u64 = monochromatic_old_leftover_removal::free_room::total_bytes(&storage)?;
        return Some(
            monochromatic_old_leftover_removal::free_room::RoomBudget::start(
                total,
                Box::new(move || {
                    return monochromatic_old_leftover_removal::free_room::free_bytes(&storage);
                }),
            ),
        );
    }

    /// Removes one image through every reference that names it with a plain `podman rmi`,
    /// never forcing.
    /// Why:
    /// Podman refuses an image with more than one tag when it is named by id,
    /// and untags it rather than deleting it while another tag of it remains.
    fn remove_image(
        &self,
        references: &[String],
    ) -> Result<(), String> {
        let mut arguments: Vec<&str> = vec!["rmi"];
        arguments.extend(references.iter().map(String::as_str));
        run(&self.program, &arguments, REMOVE_LIMIT)?;
        return Ok(());
    }

    /// Removes a volume with a plain `podman volume rm`,
    /// never forcing.
    fn remove_volume(
        &self,
        name: &str,
    ) -> Result<(), String> {
        run(&self.program, &["volume", "rm", name], REMOVE_LIMIT)?;
        return Ok(());
    }

    /// What Podman says now about one container.
    fn container_now(
        &self,
        id: &str,
    ) -> Result<ContainerNow, String> {
        return stopped_containers::container_now(&self.program, id);
    }

    /// The bytes one container wrote itself.
    fn container_size(
        &self,
        id: &str,
    ) -> Result<u64, String> {
        return stopped_containers::container_size(&self.program, id);
    }

    /// Removes a stopped container with a plain `podman rm`.
    fn remove_stopped_container(
        &self,
        id: &str,
    ) -> Result<(), String> {
        return stopped_containers::remove_stopped_container(&self.program, id);
    }

    /// Removes a Buildah working container with `podman rm --force`.
    /// Why:
    /// A leftover can stay mounted after its build ended,
    /// and Podman's plain `rm` refuses a mounted container;
    /// the running-build check before it is what keeps a running build's container.
    fn remove_container(
        &self,
        id: &str,
    ) -> Result<(), String> {
        run(&self.program, &["rm", "--force", id], REMOVE_LIMIT)?;
        return Ok(());
    }
}

/// The tests of the real reader.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "podman_real_tests.rs"]
mod podman_real_tests;
