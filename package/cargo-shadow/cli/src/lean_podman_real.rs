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
//! and a refusal that says the image is not known is read as gone rather than as a failure.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const realPodman = (limits: Limits): PodmanApi
//! ```

/// Child processes and time.
use std::{
    process::Command,
    time::Duration,
};

/// The bounded run.
use crate::bounded_run::{
    Bound,
    RunError,
    output_within,
};
/// The cleanup's interface and records.
use crate::lean_podman_cleanup::{
    Container,
    Image,
    PodmanApi,
    Volume,
    builds_running,
};
/// Timestamps with an offset.
use crate::time_text::parse_rfc3339_millis;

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

/// What Podman answers when a reference names no image.
/// Why:
/// A tag a build moved is not a failure of the pass,
/// and Podman's own words are how the two are told apart.
/// Both are the producer's:
/// `no such object` is what `podman image inspect` prints for a name it cannot look up
/// (`cmd/podman/inspect/inspect.go:240` of podman v5.5.0,
/// `fmt.Errorf("no such object: %q", name)`),
/// and `no such image` is the words of the storage error that lookup is answered with,
/// which are in the installed `podman` 6.2.1 binary (`strings /usr/bin/podman`,
/// read 2026-11-28).
/// The list held `unable to find image` as well,
/// which no `podman image inspect` prints and which is not in that binary,
/// so it is gone:
/// a word nothing prints makes a form that is really there read as unaskable,
/// and the image is kept
/// (Low 8 of the alpha.21 read).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOT_AN_IMAGE = ['no such image', 'no such object'];
/// ```
pub const NOT_AN_IMAGE: [&str; 2] = ["no such image", "no such object"];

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
/// `fn run(arguments: &[&str], limit: Duration) -> Result<String, String>` runs `podman` with a deadline and returns standard output.
/// Why:
/// Every Podman call goes through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function run(args: string[], limit: number): string  // throws
/// ```
fn run(
    program: &std::path::Path,
    arguments: &[&str],
    limit: Duration,
) -> Result<String, String> {
    let bound: Bound = Bound {
        limit,
        what: format!("podman {}", arguments.join(" ")),
        rerun: String::from("cargo-shadow lean"),
    };
    return match output_within(Command::new(program).args(arguments), None, &bound) {
        Ok(output) if output.status.success() => {
            Ok(String::from_utf8_lossy(&output.stdout).to_string())
        }
        Ok(output) => Err(String::from_utf8_lossy(&output.stderr).trim().to_string()),
        Err(RunError::TimedOut {
            what,
            limit: passed,
            ..
        }) => Err(format!(
            "{what} did not finish within {} s",
            passed.as_secs()
        )),
        Err(other) => Err(other.to_string()),
    };
}

/// What:
/// `pub fn parse_images(text: &str) -> Result<Vec<Image>, String>` reads `podman images --all --format json`.
/// Why:
/// One row per tag,
/// or one `<none>` row for an untagged image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function parseImages(text: string): Image[]
/// ```
pub fn parse_images(text: &str) -> Result<Vec<Image>, String> {
    let value: serde_json::Value = match serde_json::from_str(text) {
        Ok(parsed) => parsed,
        Err(error) => return Err(error.to_string()),
    };
    let Some(list) = value.as_array() else {
        return Err(String::from("the image list is not an array"));
    };
    let mut images: Vec<Image> = Vec::new();
    for entry in list {
        let id: String = entry
            .get("Id")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .chars()
            .take(12)
            .collect();
        let created: i64 = entry
            .get("Created")
            .and_then(serde_json::Value::as_i64)
            .unwrap_or(0);
        let mut named: bool = false;
        if let Some(names) = entry.get("Names").and_then(serde_json::Value::as_array) {
            for name in names.iter().filter_map(serde_json::Value::as_str) {
                if let Some((repository, tag)) = name.rsplit_once(':')
                    && !tag.contains('/')
                {
                    images.push(Image {
                        id: id.clone(),
                        repository: repository.to_string(),
                        tag: tag.to_string(),
                        created,
                    });
                    named = true;
                }
            }
        }
        if !named {
            images.push(Image {
                id,
                repository: String::from("<none>"),
                tag: String::from("<none>"),
                created,
            });
        }
    }
    return Ok(images);
}

/// What:
/// `pub fn parse_volumes(text: &str) -> Result<Vec<Volume>, String>` reads `podman volume ls --format json`.
/// Why:
/// The creation time is an RFC 3339 string with an offset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function parseVolumes(text: string): Volume[]
/// ```
pub fn parse_volumes(text: &str) -> Result<Vec<Volume>, String> {
    let value: serde_json::Value = match serde_json::from_str(text) {
        Ok(parsed) => parsed,
        Err(error) => return Err(error.to_string()),
    };
    let Some(list) = value.as_array() else {
        return Err(String::from("the volume list is not an array"));
    };
    let mut volumes: Vec<Volume> = Vec::new();
    for entry in list {
        let name: String = entry
            .get("Name")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string();
        let created: i64 = match entry
            .get("CreatedAt")
            .and_then(serde_json::Value::as_str)
            .and_then(parse_rfc3339_millis)
        {
            Some(millis) => millis / 1_000,
            None => i64::MAX,
        };
        if !name.is_empty() {
            volumes.push(Volume {
                name,
                created,
            });
        }
    }
    return Ok(volumes);
}

/// What:
/// `pub fn parse_containers(text: &str) -> Result<Vec<Container>, String>` reads `podman ps --all --external --no-trunc --format json`.
/// Why:
/// Each row keeps the image id,
/// creation time,
/// state and command the judgement needs,
/// and a row with no id is dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function parseContainers(text: string): Container[]
/// ```
pub fn parse_containers(text: &str) -> Result<Vec<Container>, String> {
    let value: serde_json::Value = match serde_json::from_str(text) {
        Ok(parsed) => parsed,
        Err(error) => return Err(error.to_string()),
    };
    let Some(list) = value.as_array() else {
        return Err(String::from("the container list is not an array"));
    };
    let mut containers: Vec<Container> = Vec::new();
    for entry in list {
        let id: String = entry
            .get("Id")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .trim()
            .to_string();
        if id.is_empty() {
            continue;
        }
        let image_id: String = entry
            .get("ImageID")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .trim()
            .chars()
            .take(12)
            .collect();
        let created: i64 = entry
            .get("Created")
            .and_then(serde_json::Value::as_i64)
            .unwrap_or(i64::MAX);
        let state: String = entry
            .get("State")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string();
        let mut command: Vec<String> = Vec::new();
        if let Some(list) = entry.get("Command").and_then(serde_json::Value::as_array) {
            for part in list.iter().filter_map(serde_json::Value::as_str) {
                command.push(part.to_string());
            }
        } else if let Some(text) = entry.get("Command").and_then(serde_json::Value::as_str)
            && !text.is_empty()
        {
            command.push(text.to_string());
        }
        containers.push(Container {
            id,
            image_id,
            created,
            state,
            command,
        });
    }
    return Ok(containers);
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
        deadline: &crate::lean_identity::Deadline,
    ) -> Result<bool, String> {
        return builds_running(
            &self.proc_root,
            rustix::process::geteuid().as_raw(),
            deadline,
        );
    }

    /// Lists the volumes no container uses.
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
        let bound: Bound = Bound {
            limit: INSPECT_LIMIT,
            what: format!("podman image inspect --format {{{{.Id}}}} {reference}"),
            rerun: String::from("cargo-shadow lean"),
        };
        return match output_within(
            Command::new(&self.program)
                .args(["image", "inspect", "--format", "{{.Id}}", reference]),
            None,
            &bound,
        ) {
            Ok(output) if output.status.success() => {
                let text: String = short_id(&String::from_utf8_lossy(&output.stdout));
                return Ok(if text.is_empty() { None } else { Some(text) });
            }
            Ok(output) => {
                let said: String = String::from_utf8_lossy(&output.stderr).trim().to_string();
                // What: `NOT_AN_IMAGE` is the word Podman answers with when the name is not there.
                // Why: a reference that names no image now is no failure of the pass, it is an answer.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (NOT_AN_IMAGE.test(said)) return undefined;
                // ```
                if NOT_AN_IMAGE.iter().any(|word| {
                    return said.contains(word);
                }) {
                    return Ok(None);
                }
                return Err(said);
            }
            Err(RunError::TimedOut {
                what,
                limit: passed,
                ..
            }) => Err(format!(
                "{what} did not finish within {} s",
                passed.as_secs()
            )),
            Err(other) => Err(other.to_string()),
        };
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
#[path = "lean_podman_real_tests.rs"]
mod lean_podman_real_tests;
